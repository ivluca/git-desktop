//! Desktop integration: opening URLs/terminals/editors and GitHub credentials.
use crate::git::runner;
use std::{
    path::Path,
    process::{Command, Stdio},
};

fn which(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| std::env::split_paths(&p).any(|d| d.join(bin).is_file()))
        .unwrap_or(false)
}

fn spawn_detached(cmd: &str, args: &[&str], cwd: Option<&Path>) -> bool {
    let mut c = Command::new(cmd);
    c.args(args).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    if let Some(d) = cwd {
        c.current_dir(d);
    }
    c.spawn().is_ok()
}

pub fn open_uri(uri: &str) -> bool {
    spawn_detached("xdg-open", &[uri], None)
}

pub fn show_in_file_manager(path: &Path) -> bool {
    let dir = if path.is_dir() { path } else { path.parent().unwrap_or(path) };
    spawn_detached("xdg-open", &[&dir.to_string_lossy()], None)
}

pub fn open_terminal(dir: &Path) -> bool {
    let d = dir.to_string_lossy().to_string();
    if which("ptyxis") {
        return spawn_detached("ptyxis", &["--new-window", "-d", &d], Some(dir));
    }
    if which("gnome-terminal") {
        return spawn_detached("gnome-terminal", &["--working-directory", &d], Some(dir));
    }
    if which("kgx") {
        return spawn_detached("kgx", &["--working-directory", &d], Some(dir));
    }
    if which("konsole") {
        return spawn_detached("konsole", &["--workdir", &d], Some(dir));
    }
    spawn_detached("x-terminal-emulator", &[], Some(dir))
}

pub fn open_in_editor(path: &Path) -> bool {
    let p = path.to_string_lossy().to_string();
    for ed in ["code", "codium", "gnome-text-editor", "gedit"] {
        if which(ed) {
            return spawn_detached(ed, &[&p], None);
        }
    }
    open_uri(&p)
}

/// `git@github.com:o/r.git` / `https://github.com/o/r.git` -> `https://github.com/o/r`
pub fn github_web_url(remote_url: &str) -> Option<String> {
    let u = remote_url.trim();
    let rest = u
        .strip_prefix("git@github.com:")
        .or_else(|| u.strip_prefix("https://github.com/"))
        .or_else(|| u.strip_prefix("ssh://git@github.com/"))
        .or_else(|| u.strip_prefix("http://github.com/"))?;
    let rest = rest.trim_end_matches('/').trim_end_matches(".git");
    Some(format!("https://github.com/{rest}"))
}

fn askpass_path() -> std::path::PathBuf {
    crate::app::config::config_dir().join("askpass.sh")
}

/// Makes git use the stored GitHub credentials for HTTPS remotes (SSH is untouched).
pub fn install_credentials(user: &str, token: &str) {
    use std::os::unix::fs::PermissionsExt;
    let dir = crate::app::config::config_dir();
    let _ = std::fs::create_dir_all(&dir);
    let p = askpass_path();
    let script = "#!/bin/sh\ncase \"$1\" in\n  *sername*) printf '%s\\n' \"$GHD_ASKPASS_USER\" ;;\n  *) printf '%s\\n' \"$GHD_ASKPASS_TOKEN\" ;;\nesac\n";
    if std::fs::write(&p, script).is_ok() {
        let _ = std::fs::set_permissions(&p, std::fs::Permissions::from_mode(0o700));
        runner::set_extra_env(vec![
            ("GIT_ASKPASS".into(), p.to_string_lossy().into_owned()),
            ("GHD_ASKPASS_USER".into(), user.to_string()),
            ("GHD_ASKPASS_TOKEN".into(), token.to_string()),
        ]);
    }
}

pub fn clear_credentials() {
    runner::set_extra_env(Vec::new());
}

/// Reads the login and token from an authenticated GitHub CLI, if present.
pub async fn import_from_gh() -> Result<(String, String), String> {
    let tok = tokio::process::Command::new("gh")
        .args(["auth", "token"])
        .output()
        .await
        .map_err(|_| "GitHub CLI (gh) is not installed".to_string())?;
    if !tok.status.success() {
        return Err("gh is not logged in. Run `gh auth login` first.".into());
    }
    let token = String::from_utf8_lossy(&tok.stdout).trim().to_string();
    let user = tokio::process::Command::new("gh")
        .args(["api", "user", "--jq", ".login"])
        .output()
        .await
        .map_err(|e| e.to_string())?;
    let login = String::from_utf8_lossy(&user.stdout).trim().to_string();
    if token.is_empty() || login.is_empty() {
        return Err("Could not read the GitHub account from gh".into());
    }
    Ok((login, token))
}
