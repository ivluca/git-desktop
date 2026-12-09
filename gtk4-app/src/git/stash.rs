use super::{diff, diff::FileDiff, runner::{run_git, GitError}};
use std::path::Path;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StashEntry {
    pub index: usize,
    pub message: String,
}

pub async fn stash_all(repo: &Path) -> Result<(), GitError> {
    run_git(repo, &["stash", "push", "--include-untracked", "-m", "GitHub Desktop Lite stash"]).await?;
    Ok(())
}

pub async fn list_stashes(repo: &Path) -> Result<Vec<StashEntry>, GitError> {
    let out = run_git(repo, &["stash", "list", "--format=%gs"]).await?;
    Ok(out
        .stdout_str()
        .lines()
        .enumerate()
        .map(|(index, l)| StashEntry { index, message: l.to_string() })
        .collect())
}

pub async fn stash_diff(repo: &Path, index: usize) -> Result<FileDiff, GitError> {
    let r = format!("stash@{{{index}}}");
    let out = run_git(repo, &["stash", "show", "-p", "--include-untracked", "--no-color", &r]).await?;
    Ok(diff::parse_unified_diff(&out.stdout))
}

pub async fn apply(repo: &Path, index: usize, drop: bool) -> Result<(), GitError> {
    let r = format!("stash@{{{index}}}");
    run_git(repo, &["stash", if drop { "pop" } else { "apply" }, &r]).await?;
    Ok(())
}

pub async fn drop(repo: &Path, index: usize) -> Result<(), GitError> {
    run_git(repo, &["stash", "drop", &format!("stash@{{{index}}}")]).await?;
    Ok(())
}
