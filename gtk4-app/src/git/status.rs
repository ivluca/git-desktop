use super::runner::{run_git, run_git_stdin, GitError};
use std::path::Path;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ChangeKind {
    Modified,
    Added,
    Deleted,
    Renamed,
    Copied,
    Untracked,
    Conflicted,
}

impl ChangeKind {
    pub fn badge(self) -> &'static str {
        match self {
            ChangeKind::Modified => "M",
            ChangeKind::Added => "+",
            ChangeKind::Deleted => "-",
            ChangeKind::Renamed => "R",
            ChangeKind::Copied => "C",
            ChangeKind::Untracked => "?",
            ChangeKind::Conflicted => "!",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChangedFile {
    pub path: String,
    pub orig_path: Option<String>,
    pub kind: ChangeKind,
    pub staged: bool,
    pub unstaged: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum RepoOp {
    #[default]
    None,
    Merge,
    Rebase,
    CherryPick,
    Revert,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct StatusResult {
    pub op: RepoOp,
    pub branch: Option<String>,
    pub upstream: Option<String>,
    pub ahead: u32,
    pub behind: u32,
    pub head_oid: Option<String>,
    pub files: Vec<ChangedFile>,
}

pub async fn get_status(repo: &Path) -> Result<StatusResult, GitError> {
    // --no-optional-locks: `git status` must not rewrite .git/index, otherwise
    // our own file watcher would see the write and trigger an endless refresh loop.
    let out = run_git(repo, &["--no-optional-locks", "status", "--porcelain=v2", "--branch", "-z"]).await?;
    let mut st = parse_porcelain_v2(&out.stdout);
    st.op = detect_op(repo);
    Ok(st)
}

fn detect_op(repo: &Path) -> RepoOp {
    let g = repo.join(".git");
    if g.join("MERGE_HEAD").exists() {
        RepoOp::Merge
    } else if g.join("rebase-merge").exists() || g.join("rebase-apply").exists() {
        RepoOp::Rebase
    } else if g.join("CHERRY_PICK_HEAD").exists() {
        RepoOp::CherryPick
    } else if g.join("REVERT_HEAD").exists() {
        RepoOp::Revert
    } else {
        RepoOp::None
    }
}

/// Parses `git status --porcelain=v2 --branch -z` output.
pub fn parse_porcelain_v2(raw: &[u8]) -> StatusResult {
    let mut res = StatusResult::default();
    let entries: Vec<&[u8]> = raw.split(|&b| b == 0).collect();
    let mut i = 0;

    while i < entries.len() {
        let entry = entries[i];
        if entry.is_empty() {
            i += 1;
            continue;
        }
        let line = String::from_utf8_lossy(entry);
        if let Some(rest) = line.strip_prefix("# ") {
            if let Some(v) = rest.strip_prefix("branch.oid ") {
                if v != "(initial)" {
                    res.head_oid = Some(v.to_string());
                }
            } else if let Some(v) = rest.strip_prefix("branch.head ") {
                if v != "(detached)" {
                    res.branch = Some(v.to_string());
                }
            } else if let Some(v) = rest.strip_prefix("branch.upstream ") {
                res.upstream = Some(v.to_string());
            } else if let Some(v) = rest.strip_prefix("branch.ab ") {
                for tok in v.split_whitespace() {
                    if let Some(n) = tok.strip_prefix('+') {
                        res.ahead = n.parse().unwrap_or(0);
                    } else if let Some(n) = tok.strip_prefix('-') {
                        res.behind = n.parse().unwrap_or(0);
                    }
                }
            }
        } else if let Some(path) = line.strip_prefix("? ") {
            res.files.push(ChangedFile {
                path: path.to_string(),
                orig_path: None,
                kind: ChangeKind::Untracked,
                staged: false,
                unstaged: true,
            });
        } else if line.starts_with("1 ") || line.starts_with("2 ") || line.starts_with("u ") {
            let is_rename = line.starts_with("2 ");
            let is_unmerged = line.starts_with("u ");
            // Format:
            // 1 XY sub mH mI mW hH hI path
            // 2 XY sub mH mI mW hH hI Xscore path\0origPath
            // u XY sub m1 m2 m3 mW h1 h2 h3 path
            let min_fields = if is_unmerged { 11 } else if is_rename { 10 } else { 9 };
            let parts: Vec<&str> = line.splitn(min_fields, ' ').collect();
            if parts.len() == min_fields {
                let xy = parts[1].as_bytes();
                let x = xy.first().copied().unwrap_or(b'.');
                let y = xy.get(1).copied().unwrap_or(b'.');
                let path = parts[min_fields - 1].to_string();
                let orig_path = if is_rename && i + 1 < entries.len() {
                    i += 1;
                    Some(String::from_utf8_lossy(entries[i]).into_owned())
                } else {
                    None
                };

                let kind = if is_unmerged {
                    ChangeKind::Conflicted
                } else {
                    match (x, y) {
                        (b'R', _) | (_, b'R') => ChangeKind::Renamed,
                        (b'C', _) | (_, b'C') => ChangeKind::Copied,
                        (b'A', _) => ChangeKind::Added,
                        (b'D', _) | (_, b'D') => ChangeKind::Deleted,
                        _ => ChangeKind::Modified,
                    }
                };
                res.files.push(ChangedFile {
                    path,
                    orig_path,
                    kind,
                    staged: x != b'.' && x != b'?',
                    unstaged: y != b'.',
                });
            }
        }
        i += 1;
    }

    res
}

pub async fn stage_file(repo: &Path, path: &str) -> Result<(), GitError> {
    run_git_stdin(repo, &["add", "--pathspec-from-file=-", "--pathspec-file-nul"], format!("{path}\0").as_bytes())
        .await?;
    Ok(())
}

pub async fn unstage_file(repo: &Path, path: &str, has_head: bool) -> Result<(), GitError> {
    if has_head {
        run_git_stdin(
            repo,
            &["reset", "-q", "HEAD", "--pathspec-from-file=-", "--pathspec-file-nul"],
            format!("{path}\0").as_bytes(),
        )
        .await?;
    } else {
        run_git_stdin(
            repo,
            &["rm", "--cached", "-q", "--pathspec-from-file=-", "--pathspec-file-nul"],
            format!("{path}\0").as_bytes(),
        )
        .await?;
    }
    Ok(())
}

pub async fn stage_all(repo: &Path) -> Result<(), GitError> {
    run_git(repo, &["add", "-A"]).await?;
    Ok(())
}

pub async fn unstage_all(repo: &Path, has_head: bool) -> Result<(), GitError> {
    if has_head {
        run_git(repo, &["reset", "-q", "HEAD"]).await?;
    } else {
        run_git(repo, &["rm", "-r", "--cached", "-q", "."]).await?;
    }
    Ok(())
}

pub async fn discard_file(repo: &Path, file: &ChangedFile) -> Result<(), GitError> {
    if file.kind == ChangeKind::Untracked {
        let full = repo.join(&file.path);
        if full.is_dir() {
            tokio::fs::remove_dir_all(&full)
                .await
                .map_err(|e| GitError { message: e.to_string(), code: -1 })?;
        } else if full.exists() {
            tokio::fs::remove_file(&full)
                .await
                .map_err(|e| GitError { message: e.to_string(), code: -1 })?;
        }
    } else {
        run_git(repo, &["checkout", "--", &file.path]).await?;
    }
    Ok(())
}
