use std::{path::Path, process::Stdio};
use tokio::{
    io::{AsyncWriteExt, BufReader},
    process::Command,
};

#[derive(Debug, Clone)]
pub struct GitOutput {
    pub code: i32,
    pub stdout: Vec<u8>,
    pub stderr: String,
}

impl GitOutput {
    pub fn stdout_str(&self) -> String {
        String::from_utf8_lossy(&self.stdout).into_owned()
    }
}

#[derive(Debug, Clone)]
pub struct GitError {
    pub message: String,
    pub code: i32,
}

impl std::fmt::Display for GitError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}

impl std::error::Error for GitError {}

static EXTRA_ENV: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::new(Vec::new());
static WRITE_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Environment applied to every git invocation (e.g. GIT_ASKPASS + token).
pub fn set_extra_env(vars: Vec<(String, String)>) {
    *EXTRA_ENV.lock().unwrap() = vars;
}

/// Read-only commands can run concurrently; everything else is serialized so
/// rapid UI actions never fight over `.git/index.lock`.
fn is_read_only(args: &[&str]) -> bool {
    let sub = args.iter().find(|a| !a.starts_with('-')).copied().unwrap_or("");
    matches!(
        sub,
        "status" | "diff" | "log" | "show" | "for-each-ref" | "rev-parse" | "remote"
            | "diff-tree" | "ls-files" | "cat-file" | "rev-list" | "config" | "version"
    ) || (sub == "stash" && args.contains(&"list"))
        || (sub == "stash" && args.contains(&"show"))
}

async fn lock_for(args: &[&str]) -> Option<tokio::sync::MutexGuard<'static, ()>> {
    if is_read_only(args) {
        None
    } else {
        Some(WRITE_LOCK.lock().await)
    }
}

fn error_text(args: &[&str], code: i32, stderr: &str, stdout: &[u8]) -> String {
    let e = stderr.trim();
    if !e.is_empty() {
        return e.to_string();
    }
    let o = String::from_utf8_lossy(stdout);
    let o = o.trim();
    if !o.is_empty() {
        return o.to_string();
    }
    format!("git {} exited with code {code}", args.join(" "))
}

fn base_cmd(cwd: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new("git");
    cmd.args(args)
        .current_dir(cwd)
        .env("TERM", "dumb")
        .env("LC_ALL", "C.UTF-8")
        .env("GIT_TERMINAL_PROMPT", "0")
        .env("GIT_EDITOR", "true")
        .env("GIT_MERGE_AUTOEDIT", "no");
    for (k, v) in EXTRA_ENV.lock().unwrap().iter() {
        cmd.env(k, v);
    }
    cmd
}

pub async fn run_git(cwd: &Path, args: &[&str]) -> Result<GitOutput, GitError> {
    let _g = lock_for(args).await;
    let out = base_cmd(cwd, args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| GitError { message: format!("Failed to run git: {e}"), code: -1 })?;

    let code = out.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if code != 0 {
        return Err(GitError { message: error_text(args, code, &stderr, &out.stdout), code });
    }
    Ok(GitOutput { code, stdout: out.stdout, stderr })
}

/// Like `run_git`, but allows specific non-zero exit codes (e.g. `git diff` returning 1).
pub async fn run_git_allow(cwd: &Path, args: &[&str], ok_codes: &[i32]) -> Result<GitOutput, GitError> {
    let out = base_cmd(cwd, args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .output()
        .await
        .map_err(|e| GitError { message: format!("Failed to run git: {e}"), code: -1 })?;

    let code = out.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if code != 0 && !ok_codes.contains(&code) {
        return Err(GitError { message: stderr.trim().to_string(), code });
    }
    Ok(GitOutput { code, stdout: out.stdout, stderr })
}

pub async fn run_git_stdin(cwd: &Path, args: &[&str], stdin_data: &[u8]) -> Result<GitOutput, GitError> {
    let _g = lock_for(args).await;
    let mut child = base_cmd(cwd, args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| GitError { message: format!("Failed to spawn git: {e}"), code: -1 })?;

    if let Some(mut sin) = child.stdin.take() {
        let _ = sin.write_all(stdin_data).await;
    }
    let out = child
        .wait_with_output()
        .await
        .map_err(|e| GitError { message: format!("git wait error: {e}"), code: -1 })?;
    let code = out.status.code().unwrap_or(-1);
    let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
    if code != 0 {
        return Err(GitError { message: stderr.trim().to_string(), code });
    }
    Ok(GitOutput { code, stdout: out.stdout, stderr })
}

/// Runs git and streams stderr progress lines (`\r` or `\n` separated) to `on_line`.
pub async fn run_git_progress(
    cwd: &Path,
    args: &[&str],
    mut on_line: impl FnMut(String),
) -> Result<GitOutput, GitError> {
    let _g = lock_for(args).await;
    let mut child = base_cmd(cwd, args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| GitError { message: format!("Failed to spawn git: {e}"), code: -1 })?;

    let stderr_pipe = child.stderr.take();
    let mut stderr_all = String::new();

    if let Some(pipe) = stderr_pipe {
        let mut reader = BufReader::new(pipe);
        let mut buf = Vec::new();
        loop {
            buf.clear();
            let mut byte = [0u8; 1];
            let mut got = 0usize;
            while let Ok(n) = tokio::io::AsyncReadExt::read(&mut reader, &mut byte).await {
                if n == 0 {
                    break;
                }
                got += 1;
                if byte[0] == b'\n' || byte[0] == b'\r' {
                    break;
                }
                buf.push(byte[0]);
                if buf.len() > 4096 {
                    break;
                }
            }
            if got == 0 && buf.is_empty() {
                break;
            }
            let line = String::from_utf8_lossy(&buf).trim().to_string();
            if !line.is_empty() {
                stderr_all.push_str(&line);
                stderr_all.push('\n');
                on_line(line);
            }
        }
    }

    let out = child
        .wait_with_output()
        .await
        .map_err(|e| GitError { message: format!("git wait error: {e}"), code: -1 })?;
    let code = out.status.code().unwrap_or(-1);
    if code != 0 {
        return Err(GitError {
            message: if stderr_all.trim().is_empty() {
                format!("git {} exited with code {code}", args.join(" "))
            } else {
                stderr_all.trim().to_string()
            },
            code,
        });
    }
    Ok(GitOutput { code, stdout: out.stdout, stderr: stderr_all })
}
