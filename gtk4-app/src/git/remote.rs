use super::runner::{run_git, run_git_progress, run_git_stdin, GitError};
use std::path::Path;

pub async fn commit(repo: &Path, summary: &str, description: &str, amend: bool) -> Result<(), GitError> {
    let msg = if description.trim().is_empty() {
        summary.trim().to_string()
    } else {
        format!("{}\n\n{}", summary.trim(), description.trim())
    };
    let mut args = vec!["commit", "-F", "-"];
    if amend {
        args.push("--amend");
    }
    run_git_stdin(repo, &args, msg.as_bytes()).await?;
    Ok(())
}

pub async fn fetch(repo: &Path, on_progress: impl FnMut(String)) -> Result<(), GitError> {
    run_git_progress(repo, &["fetch", "--prune", "--progress"], on_progress).await?;
    Ok(())
}

pub async fn pull(repo: &Path, on_progress: impl FnMut(String)) -> Result<(), GitError> {
    run_git_progress(repo, &["pull", "--progress"], on_progress).await?;
    Ok(())
}

pub async fn push(
    repo: &Path,
    branch: &str,
    has_upstream: bool,
    force: bool,
    on_progress: impl FnMut(String),
) -> Result<(), GitError> {
    let mut args = vec!["push", "--progress"];
    if force {
        args.push("--force-with-lease");
    }
    if !has_upstream {
        args.push("-u");
        args.push("origin");
        args.push(branch);
    }
    run_git_progress(repo, &args, on_progress).await?;
    Ok(())
}

pub async fn clone_repo(url: &str, dest: &Path, on_progress: impl FnMut(String)) -> Result<(), GitError> {
    let parent = dest.parent().unwrap_or_else(|| Path::new("/"));
    let dest_s = dest.to_string_lossy();
    run_git_progress(parent, &["clone", "--progress", url, &dest_s], on_progress).await?;
    Ok(())
}

pub async fn get_remotes(repo: &Path) -> Result<Vec<(String, String)>, GitError> {
    let out = run_git(repo, &["remote", "-v"]).await?;
    let mut remotes = Vec::new();
    for line in out.stdout_str().lines() {
        if line.ends_with("(fetch)") {
            let mut it = line.split_whitespace();
            if let (Some(name), Some(url)) = (it.next(), it.next()) {
                remotes.push((name.to_string(), url.to_string()));
            }
        }
    }
    Ok(remotes)
}

pub async fn get_config_value(repo: Option<&Path>, key: &str) -> Option<String> {
    let cwd = repo.unwrap_or_else(|| Path::new("/"));
    let args = if repo.is_some() {
        vec!["config", "--get", key]
    } else {
        vec!["config", "--global", "--get", key]
    };
    run_git(cwd, &args).await.ok().map(|o| o.stdout_str().trim().to_string())
}

pub async fn set_global_config(key: &str, val: &str) -> Result<(), GitError> {
    run_git(Path::new("/"), &["config", "--global", key, val]).await?;
    Ok(())
}
