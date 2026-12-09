use super::runner::{run_git, GitError};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct BranchInfo {
    pub name: String,
    pub is_current: bool,
    pub is_remote: bool,
    pub upstream: Option<String>,
}

pub async fn list_branches(repo: &Path) -> Result<Vec<BranchInfo>, GitError> {
    let out = run_git(
        repo,
        &[
            "for-each-ref",
            "--format=%(HEAD)\t%(refname:short)\t%(refname)\t%(upstream:short)",
            "refs/heads",
            "refs/remotes",
        ],
    )
    .await?;

    let mut list = Vec::new();
    for line in out.stdout_str().lines() {
        let parts: Vec<&str> = line.splitn(4, '\t').collect();
        if parts.len() < 3 {
            continue;
        }
        let is_remote = parts[2].starts_with("refs/remotes/");
        let name = parts[1].to_string();
        if is_remote && name.ends_with("/HEAD") {
            continue;
        }
        list.push(BranchInfo {
            name,
            is_current: parts[0] == "*",
            is_remote,
            upstream: parts.get(3).filter(|s| !s.is_empty()).map(|s| s.to_string()),
        });
    }
    Ok(list)
}

pub async fn checkout_branch(repo: &Path, name: &str, is_remote: bool) -> Result<(), GitError> {
    if is_remote {
        let local = name.split_once('/').map(|(_, b)| b).unwrap_or(name);
        run_git(repo, &["checkout", "-B", local, "--track", name]).await?;
    } else {
        run_git(repo, &["checkout", name]).await?;
    }
    Ok(())
}

pub async fn create_branch(repo: &Path, name: &str) -> Result<(), GitError> {
    run_git(repo, &["checkout", "-b", name]).await?;
    Ok(())
}

pub async fn delete_branch(repo: &Path, name: &str, force: bool) -> Result<(), GitError> {
    run_git(repo, &["branch", if force { "-D" } else { "-d" }, name]).await?;
    Ok(())
}
