use super::runner::{run_git, run_git_allow, GitError};
use super::status::{ChangeKind, ChangedFile};
use std::path::Path;

const MAX_DIFF_LINES: usize = 60_000;
const MAX_UNTRACKED_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiffLineKind {
    HunkHeader,
    Add,
    Delete,
    Context,
}

#[derive(Debug, Clone)]
pub struct DiffLine {
    pub kind: DiffLineKind,
    pub old_no: Option<u32>,
    pub new_no: Option<u32>,
    pub text: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DiffSource {
    /// Index vs working tree: hunks can be staged or discarded.
    Unstaged,
    /// HEAD vs index: hunks can be unstaged.
    Staged,
    /// Read-only views (new untracked file, commits, stashes).
    #[default]
    ReadOnly,
}

#[derive(Debug, Clone)]
pub struct Hunk {
    /// Index of this hunk's header inside `FileDiff::lines`.
    pub header_line: usize,
    /// The hunk exactly as git printed it (header line + body).
    pub raw: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct FileDiff {
    pub is_binary: bool,
    pub truncated: bool,
    pub source: DiffSource,
    pub lines: Vec<DiffLine>,
    /// File header lines (`diff --git`, `---`, `+++`, ...), needed to build patches.
    pub header: Vec<String>,
    pub hunks: Vec<Hunk>,
}

impl FileDiff {
    /// A standalone patch containing only hunk `idx`.
    pub fn patch_for_hunk(&self, idx: usize) -> Option<String> {
        let h = self.hunks.get(idx)?;
        let mut p = String::new();
        for l in &self.header {
            p.push_str(l);
            p.push('\n');
        }
        for l in &h.raw {
            p.push_str(l);
            p.push('\n');
        }
        Some(p)
    }

    pub fn counts(&self) -> (usize, usize) {
        let a = self.lines.iter().filter(|l| l.kind == DiffLineKind::Add).count();
        let d = self.lines.iter().filter(|l| l.kind == DiffLineKind::Delete).count();
        (a, d)
    }
}

pub async fn get_working_diff(repo: &Path, file: &ChangedFile, ignore_ws: bool) -> Result<FileDiff, GitError> {
    if file.kind == ChangeKind::Untracked {
        return read_untracked_diff(repo, &file.path).await;
    }
    let ws: &[&str] = if ignore_ws { &["-w"] } else { &[] };
    // Prefer the unstaged part (so hunks can be staged); otherwise show what is staged.
    let (cached, source) = if file.unstaged {
        (false, DiffSource::Unstaged)
    } else {
        (true, DiffSource::Staged)
    };
    let mut args: Vec<&str> = vec!["--no-optional-locks", "diff", "--no-color", "-U3"];
    if cached {
        args.push("--cached");
    }
    args.extend_from_slice(ws);
    args.extend_from_slice(&["--", &file.path]);
    let out = run_git_allow(repo, &args, &[1]).await?;
    let mut d = parse_unified_diff(&out.stdout);
    d.source = source;
    Ok(d)
}

pub async fn get_commit_diff(repo: &Path, oid: &str, path: Option<&str>, ignore_ws: bool) -> Result<FileDiff, GitError> {
    let mut args = vec!["show", "--format=", "--no-color", "-U3"];
    if ignore_ws {
        args.push("-w");
    }
    args.push(oid);
    if let Some(p) = path {
        args.push("--");
        args.push(p);
    }
    let out = run_git(repo, &args).await?;
    Ok(parse_unified_diff(&out.stdout))
}

async fn read_untracked_diff(repo: &Path, rel: &str) -> Result<FileDiff, GitError> {
    let full = repo.join(rel);
    let meta = tokio::fs::metadata(&full)
        .await
        .map_err(|e| GitError { message: e.to_string(), code: -1 })?;
    if meta.is_dir() {
        return Ok(FileDiff::default());
    }
    let bytes = tokio::fs::read(&full)
        .await
        .map_err(|e| GitError { message: e.to_string(), code: -1 })?;
    let truncated = bytes.len() > MAX_UNTRACKED_BYTES;
    let slice = &bytes[..bytes.len().min(MAX_UNTRACKED_BYTES)];
    if slice.contains(&0) {
        return Ok(FileDiff { is_binary: true, ..Default::default() });
    }

    let text = String::from_utf8_lossy(slice);
    let raw_lines: Vec<&str> = text.lines().collect();
    let count = raw_lines.len().min(MAX_DIFF_LINES);
    let mut lines = Vec::with_capacity(count + 1);
    lines.push(DiffLine {
        kind: DiffLineKind::HunkHeader,
        old_no: None,
        new_no: None,
        text: format!("@@ -0,0 +1,{count} @@ (new file)"),
    });
    for (idx, l) in raw_lines.into_iter().take(MAX_DIFF_LINES).enumerate() {
        lines.push(DiffLine {
            kind: DiffLineKind::Add,
            old_no: None,
            new_no: Some((idx + 1) as u32),
            text: l.to_string(),
        });
    }
    Ok(FileDiff { truncated: truncated || lines.len() >= MAX_DIFF_LINES, lines, ..Default::default() })
}

pub fn parse_unified_diff(raw: &[u8]) -> FileDiff {
    let text = String::from_utf8_lossy(raw);
    let mut diff = FileDiff::default();
    let mut old_ln: u32 = 0;
    let mut new_ln: u32 = 0;
    let mut in_hunk = false;

    for line in text.lines() {
        if line.starts_with("Binary files ") || line == "GIT binary patch" {
            diff.is_binary = true;
            diff.lines.clear();
            diff.hunks.clear();
            return diff;
        }
        if line.starts_with("@@ ") {
            in_hunk = true;
            if let Some((o, n)) = parse_hunk_header(line) {
                old_ln = o;
                new_ln = n;
            }
            diff.hunks.push(Hunk { header_line: diff.lines.len(), raw: vec![line.to_string()] });
            diff.lines.push(DiffLine {
                kind: DiffLineKind::HunkHeader,
                old_no: None,
                new_no: None,
                text: line.to_string(),
            });
        } else if !in_hunk {
            // `diff --git`, `index`, `---`, `+++`, mode lines, ...
            diff.header.push(line.to_string());
        } else {
            if diff.lines.len() >= MAX_DIFF_LINES {
                diff.truncated = true;
                break;
            }
            if let Some(h) = diff.hunks.last_mut() {
                h.raw.push(line.to_string());
            }
            if let Some(rest) = line.strip_prefix('+') {
                diff.lines.push(DiffLine { kind: DiffLineKind::Add, old_no: None, new_no: Some(new_ln), text: rest.to_string() });
                new_ln += 1;
            } else if let Some(rest) = line.strip_prefix('-') {
                diff.lines.push(DiffLine { kind: DiffLineKind::Delete, old_no: Some(old_ln), new_no: None, text: rest.to_string() });
                old_ln += 1;
            } else if let Some(rest) = line.strip_prefix(' ') {
                diff.lines.push(DiffLine { kind: DiffLineKind::Context, old_no: Some(old_ln), new_no: Some(new_ln), text: rest.to_string() });
                old_ln += 1;
                new_ln += 1;
            } else if line.starts_with("\\ No newline") {
                diff.lines.push(DiffLine { kind: DiffLineKind::Context, old_no: None, new_no: None, text: line.to_string() });
            }
        }
    }
    diff
}

fn parse_hunk_header(line: &str) -> Option<(u32, u32)> {
    // @@ -old_start[,count] +new_start[,count] @@
    let inner = line.strip_prefix("@@ ")?.split(" @@").next()?;
    let mut parts = inner.split_whitespace();
    let old_part = parts.next()?.strip_prefix('-')?;
    let new_part = parts.next()?.strip_prefix('+')?;
    let o = old_part.split(',').next()?.parse().ok()?;
    let n = new_part.split(',').next()?.parse().ok()?;
    Some((o, n))
}
