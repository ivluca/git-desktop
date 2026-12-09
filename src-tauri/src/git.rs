//! Runs the system `git` and streams its output to the webview.
use base64::{engine::general_purpose::STANDARD as B64, Engine};
use std::{collections::HashMap, process::Stdio, sync::Arc};
use tauri::{AppHandle, Emitter, State};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    process::{Child, ChildStdin, Command},
    sync::Mutex,
};

#[derive(Default)]
pub struct GitProcs {
    stdin: Mutex<HashMap<String, ChildStdin>>,
    pids: Mutex<HashMap<String, u32>>,
}

async fn pump<R: AsyncReadExt + Unpin>(mut r: R, app: AppHandle, event: String) {
    let mut buf = vec![0u8; 16 * 1024];
    loop {
        match r.read(&mut buf).await {
            Ok(0) | Err(_) => break,
            Ok(n) => {
                let _ = app.emit(&event, B64.encode(&buf[..n]));
            }
        }
    }
}

/// The git subcommand, skipping global options such as `-c k=v` and `-C dir`.
fn git_subcommand(args: &[String]) -> Option<&str> {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        match a.as_str() {
            "-c" | "-C" => {
                it.next();
            }
            a if a.starts_with('-') => {}
            a => return Some(a),
        }
    }
    None
}

fn lfs_installed() -> bool {
    use std::sync::OnceLock;
    static FOUND: OnceLock<bool> = OnceLock::new();
    *FOUND.get_or_init(|| {
        std::env::var_os("PATH")
            .map(|p| std::env::split_paths(&p).any(|d| d.join("git-lfs").is_file()))
            .unwrap_or(false)
    })
}

#[tauri::command]
#[allow(clippy::too_many_arguments)]
pub async fn git_spawn(
    app: AppHandle,
    procs: State<'_, Arc<GitProcs>>,
    id: String,
    program: Option<String>,
    args: Vec<String>,
    cwd: String,
    env: HashMap<String, Option<String>>,
    stdin_b64: Option<String>,
) -> Result<(), String> {
    // git-lfs is optional. Without it `git lfs ...` fails with a confusing
    // "most similar command is refs" error, so behave as a repo without LFS:
    // succeed with empty output.
    if program.is_none() && git_subcommand(&args) == Some("lfs") && !lfs_installed() {
        let app = app.clone();
        tokio::spawn(async move {
            let _ = app.emit(&format!("git-exit-{id}"), serde_json::json!({ "code": 0 }));
        });
        return Ok(());
    }
    let mut cmd = Command::new(program.as_deref().unwrap_or("git"));
    cmd.args(&args)
        .current_dir(&cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env("TERM", "dumb");
    if program.is_none() {
        cmd.env("LC_ALL", "C.UTF-8").env("GIT_TERMINAL_PROMPT", "0");
    }
    for (k, v) in env {
        match v {
            Some(v) => cmd.env(k, v),
            None => cmd.env_remove(k),
        };
    }
    let mut child: Child = cmd.spawn().map_err(|e| format!("spawn git: {e}"))?;
    let mut stdin = child.stdin.take().ok_or("no stdin")?;
    if let Some(b64) = stdin_b64 {
        let data = B64.decode(b64).map_err(|e| e.to_string())?;
        let _ = stdin.write_all(&data).await;
        drop(stdin);
    } else {
        procs.stdin.lock().await.insert(id.clone(), stdin);
    }
    if let Some(pid) = child.id() {
        procs.pids.lock().await.insert(id.clone(), pid);
    }
    let out = child.stdout.take().unwrap();
    let err = child.stderr.take().unwrap();
    let procs = procs.inner().clone();
    tokio::spawn(async move {
        let a = tokio::spawn(pump(out, app.clone(), format!("git-out-{id}")));
        let b = tokio::spawn(pump(err, app.clone(), format!("git-err-{id}")));
        let status = child.wait().await;
        let _ = tokio::time::timeout(std::time::Duration::from_millis(500), async {
            let _ = a.await;
            let _ = b.await;
        }).await;
        procs.stdin.lock().await.remove(&id);
        procs.pids.lock().await.remove(&id);
        let code = status.ok().and_then(|s| s.code()).unwrap_or(-1);
        let _ = app.emit(&format!("git-exit-{id}"), serde_json::json!({ "code": code }));
    });
    Ok(())
}

#[tauri::command]
pub async fn git_write_stdin(
    procs: State<'_, Arc<GitProcs>>,
    id: String,
    data_b64: String,
) -> Result<(), String> {
    let data = B64.decode(data_b64).map_err(|e| e.to_string())?;
    if let Some(s) = procs.stdin.lock().await.get_mut(&id) {
        s.write_all(&data).await.map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
pub async fn git_close_stdin(procs: State<'_, Arc<GitProcs>>, id: String) -> Result<(), String> {
    procs.stdin.lock().await.remove(&id);
    Ok(())
}

#[tauri::command]
pub async fn git_kill(procs: State<'_, Arc<GitProcs>>, id: String) -> Result<(), String> {
    if let Some(pid) = procs.pids.lock().await.get(&id) {
        unsafe { libc::kill(*pid as i32, libc::SIGTERM) };
    }
    Ok(())
}

#[tauri::command]
pub async fn git_exec(
    args: Vec<String>,
    cwd: String,
    env: HashMap<String, Option<String>>,
    stdin_b64: Option<String>,
    binary: Option<bool>,
) -> Result<serde_json::Value, String> {
    if git_subcommand(&args) == Some("lfs") && !lfs_installed() {
        return Ok(serde_json::json!({ "code": 0, "stdout": "", "stderr": "", "isB64": false }));
    }
    let mut cmd = Command::new("git");
    cmd.args(&args)
        .current_dir(&cwd)
        .stdin(if stdin_b64.is_some() { Stdio::piped() } else { Stdio::null() })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env("TERM", "dumb")
        .env("LC_ALL", "C.UTF-8")
        .env("GIT_TERMINAL_PROMPT", "0");
    for (k, v) in env {
        match v {
            Some(v) => cmd.env(k, v),
            None => cmd.env_remove(k),
        };
    }
    let mut child = cmd.spawn().map_err(|e| format!("spawn git: {e}"))?;
    if let Some(b64) = stdin_b64 {
        let data = B64.decode(b64).map_err(|e| e.to_string())?;
        if let Some(mut s) = child.stdin.take() {
            let _ = s.write_all(&data).await;
        }
    }
    let out = child.wait_with_output().await.map_err(|e| format!("wait git: {e}"))?;
    let code = out.status.code().unwrap_or(-1);
    let want_b64 = binary.unwrap_or(false);
    if !want_b64 {
        if let (Ok(so), Ok(se)) = (std::str::from_utf8(&out.stdout), std::str::from_utf8(&out.stderr)) {
            return Ok(serde_json::json!({ "code": code, "stdout": so, "stderr": se, "isB64": false }));
        }
    }
    Ok(serde_json::json!({
        "code": code,
        "stdout": B64.encode(&out.stdout),
        "stderr": B64.encode(&out.stderr),
        "isB64": true,
    }))
}
