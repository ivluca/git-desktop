//! Hunk-level staging, unstaging and discarding via `git apply`.
use super::runner::{run_git_stdin, GitError};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HunkAction {
    Stage,
    Unstage,
    Discard,
}

pub async fn apply_patch(repo: &Path, patch: &str, action: HunkAction) -> Result<(), GitError> {
    let args: &[&str] = match action {
        HunkAction::Stage => &["apply", "--cached", "--recount", "--whitespace=nowarn", "-"],
        HunkAction::Unstage => &["apply", "--cached", "-R", "--recount", "--whitespace=nowarn", "-"],
        HunkAction::Discard => &["apply", "-R", "--recount", "--whitespace=nowarn", "-"],
    };
    run_git_stdin(repo, args, patch.as_bytes()).await?;
    Ok(())
}
