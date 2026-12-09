//! History-rewriting and branch operations beyond the basics.
use super::runner::{run_git, GitError};
use std::path::Path;

pub async fn undo_last_commit(repo: &Path) -> Result<(String, String), GitError> {
    let out = run_git(repo, &["log", "-1", "--format=%s%x00%b"]).await?;
    let s = out.stdout_str();
    let (summary, body) = s.split_once('\0').unwrap_or((s.as_str(), ""));
    let (summary, body) = (summary.trim().to_string(), body.trim().to_string());
    run_git(repo, &["reset", "--soft", "HEAD~1"]).await?;
    Ok((summary, body))
}

pub async fn revert_commit(repo: &Path, oid: &str) -> Result<(), GitError> {
    run_git(repo, &["revert", "--no-edit", oid]).await?;
    Ok(())
}

pub async fn cherry_pick(repo: &Path, oid: &str) -> Result<(), GitError> {
    run_git(repo, &["cherry-pick", oid]).await?;
    Ok(())
}

pub async fn reset_to(repo: &Path, oid: &str, hard: bool) -> Result<(), GitError> {
    run_git(repo, &["reset", if hard { "--hard" } else { "--soft" }, oid]).await?;
    Ok(())
}

pub async fn create_branch_at(repo: &Path, name: &str, oid: &str) -> Result<(), GitError> {
    run_git(repo, &["checkout", "-b", name, oid]).await?;
    Ok(())
}

pub async fn rename_branch(repo: &Path, old: &str, new: &str) -> Result<(), GitError> {
    run_git(repo, &["branch", "-m", old, new]).await?;
    Ok(())
}

pub async fn merge(repo: &Path, branch: &str, squash: bool) -> Result<(), GitError> {
    if squash {
        run_git(repo, &["merge", "--squash", branch]).await?;
    } else {
        run_git(repo, &["merge", "--no-edit", branch]).await?;
    }
    Ok(())
}

pub async fn rebase(repo: &Path, onto: &str) -> Result<(), GitError> {
    run_git(repo, &["rebase", onto]).await?;
    Ok(())
}

pub async fn abort_operation(repo: &Path, op: super::status::RepoOp) -> Result<(), GitError> {
    use super::status::RepoOp::*;
    let args: &[&str] = match op {
        Merge => &["merge", "--abort"],
        Rebase => &["rebase", "--abort"],
        CherryPick => &["cherry-pick", "--abort"],
        Revert => &["revert", "--abort"],
        None => return Ok(()),
    };
    run_git(repo, args).await?;
    Ok(())
}

pub async fn continue_operation(repo: &Path, op: super::status::RepoOp) -> Result<(), GitError> {
    use super::status::RepoOp::*;
    let args: &[&str] = match op {
        Merge => &["commit", "--no-edit"],
        Rebase => &["rebase", "--continue"],
        CherryPick => &["cherry-pick", "--continue"],
        Revert => &["revert", "--continue"],
        None => return Ok(()),
    };
    run_git(repo, args).await?;
    Ok(())
}

/// Discards every local change, including untracked files.
pub async fn discard_all(repo: &Path) -> Result<(), GitError> {
    if run_git(repo, &["rev-parse", "--verify", "-q", "HEAD"]).await.is_ok() {
        run_git(repo, &["reset", "--hard", "-q"]).await?;
    } else {
        run_git(repo, &["rm", "-r", "--cached", "-q", "-f", "."]).await.ok();
    }
    run_git(repo, &["clean", "-fd", "-q"]).await?;
    Ok(())
}

/// Appends `pattern` to the repository's .gitignore (creating it if needed).
pub async fn add_to_gitignore(repo: &Path, pattern: &str) -> Result<(), GitError> {
    let p = repo.join(".gitignore");
    let mut cur = tokio::fs::read_to_string(&p).await.unwrap_or_default();
    if cur.lines().any(|l| l.trim() == pattern) {
        return Ok(());
    }
    if !cur.is_empty() && !cur.ends_with('\n') {
        cur.push('\n');
    }
    cur.push_str(pattern);
    cur.push('\n');
    tokio::fs::write(&p, cur)
        .await
        .map_err(|e| GitError { message: e.to_string(), code: -1 })
}

/// (ahead, behind) of `other` relative to HEAD, plus the commits unique to `other`.
pub async fn compare_to(repo: &Path, other: &str) -> Result<(u32, u32, Vec<String>), GitError> {
    let counts = run_git(repo, &["rev-list", "--left-right", "--count", &format!("HEAD...{other}")]).await?;
    let c = counts.stdout_str();
    let mut it = c.split_whitespace();
    let ahead: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let behind: u32 = it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
    let log = run_git(repo, &["log", "--format=%h %s", "-n", "50", &format!("HEAD..{other}")]).await?;
    Ok((ahead, behind, log.stdout_str().lines().map(String::from).collect()))
}

pub async fn init_repo(path: &Path, readme_name: Option<&str>) -> Result<(), GitError> {
    tokio::fs::create_dir_all(path)
        .await
        .map_err(|e| GitError { message: e.to_string(), code: -1 })?;
    run_git(path, &["init", "-b", "main"]).await?;
    if let Some(name) = readme_name {
        let _ = tokio::fs::write(path.join("README.md"), format!("# {name}\n")).await;
    }
    Ok(())
}

pub async fn set_remote_url(repo: &Path, name: &str, url: &str) -> Result<(), GitError> {
    if run_git(repo, &["remote", "get-url", name]).await.is_ok() {
        run_git(repo, &["remote", "set-url", name, url]).await?;
    } else {
        run_git(repo, &["remote", "add", name, url]).await?;
    }
    Ok(())
}
