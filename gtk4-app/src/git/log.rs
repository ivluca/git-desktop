use super::runner::{run_git, GitError};
use std::path::Path;

#[derive(Debug, Clone)]
pub struct CommitEntry {
    pub oid: String,
    pub short_oid: String,
    pub summary: String,
    pub body: String,
    pub author: String,
    pub email: String,
    pub date_relative: String,
    pub date_abs: String,
}

#[derive(Debug, Clone)]
pub struct CommitFile {
    pub status: char,
    pub path: String,
}

pub async fn get_history(repo: &Path, skip: usize, limit: usize) -> Result<Vec<CommitEntry>, GitError> {
    let skip_s = skip.to_string();
    let limit_s = limit.to_string();
    let out = match run_git(
        repo,
        &[
            "log",
            "--skip",
            &skip_s,
            "-n",
            &limit_s,
            "--date=format:%Y-%m-%d %H:%M",
            "--format=%H%x00%h%x00%s%x00%b%x00%an%x00%ae%x00%cr%x00%ad%x1e",
        ],
    )
    .await
    {
        Ok(o) => o,
        Err(e) if e.message.contains("does not have any commits yet") => return Ok(vec![]),
        Err(e) => return Err(e),
    };
    Ok(parse_log(&out.stdout_str()))
}

pub fn parse_log(raw: &str) -> Vec<CommitEntry> {
    let mut out = Vec::new();
    for rec in raw.split('\x1e') {
        let rec = rec.trim_start_matches('\n');
        if rec.is_empty() {
            continue;
        }
        let parts: Vec<&str> = rec.splitn(8, '\0').collect();
        if parts.len() == 8 {
            out.push(CommitEntry {
                oid: parts[0].trim().to_string(),
                short_oid: parts[1].trim().to_string(),
                summary: parts[2].trim().to_string(),
                body: parts[3].trim().to_string(),
                author: parts[4].trim().to_string(),
                email: parts[5].trim().to_string(),
                date_relative: parts[6].trim().to_string(),
                date_abs: parts[7].trim().to_string(),
            });
        }
    }
    out
}

pub async fn get_commit_files(repo: &Path, oid: &str) -> Result<Vec<CommitFile>, GitError> {
    let out = run_git(repo, &["diff-tree", "--no-commit-id", "--name-status", "-r", "--root", "-z", oid]).await?;
    let s = out.stdout_str();
    let mut toks = s.split('\0').filter(|t| !t.is_empty());
    let mut files = Vec::new();
    while let Some(st) = toks.next() {
        let ch = st.chars().next().unwrap_or('M');
        if ch == 'R' || ch == 'C' {
            let _old = toks.next();
        }
        if let Some(path) = toks.next() {
            files.push(CommitFile { status: ch, path: path.to_string() });
        }
    }
    Ok(files)
}
