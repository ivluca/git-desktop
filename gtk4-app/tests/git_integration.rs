use ghd_core::git::{
    branch,
    diff::{self, DiffLineKind},
    log, remote, runner,
    status::{self, ChangeKind},
};
use std::path::PathBuf;

#[test]
fn test_parse_porcelain_v2() {
    let sample = concat!(
        "# branch.oid abcdef123456\0",
        "# branch.head main\0",
        "# branch.upstream origin/main\0",
        "# branch.ab +2 -1\0",
        "1 .M N... 100644 100644 100644 aaa bbb src/main.rs\0",
        "1 A. N... 000000 100644 100644 000 ccc src/new.rs\0",
        "2 R. N... 100644 100644 100644 aaa bbb R100 new name.rs\0old name.rs\0",
        "u UU N... 100644 100644 100644 100644 aaa bbb ccc conflict.txt\0",
        "? untracked file.txt\0",
    );
    let st = status::parse_porcelain_v2(sample.as_bytes());
    assert_eq!(st.branch.as_deref(), Some("main"));
    assert_eq!(st.upstream.as_deref(), Some("origin/main"));
    assert_eq!(st.ahead, 2);
    assert_eq!(st.behind, 1);
    assert_eq!(st.files.len(), 5);
    assert_eq!(st.files[0].kind, ChangeKind::Modified);
    assert!(!st.files[0].staged && st.files[0].unstaged);
    assert_eq!(st.files[1].kind, ChangeKind::Added);
    assert!(st.files[1].staged);
    assert_eq!(st.files[2].kind, ChangeKind::Renamed);
    assert_eq!(st.files[2].path, "new name.rs");
    assert_eq!(st.files[2].orig_path.as_deref(), Some("old name.rs"));
    assert_eq!(st.files[3].kind, ChangeKind::Conflicted);
    assert_eq!(st.files[4].kind, ChangeKind::Untracked);
}

#[test]
fn test_parse_unified_diff_and_binary() {
    let raw = b"diff --git a/a.rs b/a.rs\n@@ -10,3 +10,3 @@ fn x()\n context\n-old\n+new\n";
    let d = diff::parse_unified_diff(raw);
    assert!(!d.is_binary);
    assert_eq!(d.lines.len(), 4);
    assert_eq!(d.lines[0].kind, DiffLineKind::HunkHeader);
    assert_eq!(d.lines[1].old_no, Some(10));
    assert_eq!(d.lines[1].new_no, Some(10));
    assert_eq!(d.lines[2].kind, DiffLineKind::Delete);
    assert_eq!(d.lines[2].old_no, Some(11));
    assert_eq!(d.lines[3].kind, DiffLineKind::Add);
    assert_eq!(d.lines[3].new_no, Some(11));

    let bin = diff::parse_unified_diff(b"Binary files a/img.png and b/img.png differ\n");
    assert!(bin.is_binary);
}

#[tokio::test]
async fn test_real_desktop_repo_read() {
    let repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let st = status::get_status(&repo).await.expect("get_status on desktop repo");
    assert!(st.branch.is_some(), "expected branch on desktop repo");

    let hist = log::get_history(&repo, 0, 20).await.expect("get_history");
    assert!(!hist.is_empty(), "expected commits in desktop repo");

    let first_oid = &hist[0].oid;
    let files = log::get_commit_files(&repo, first_oid).await.expect("commit files");
    assert!(!files.is_empty());
    let cdiff = diff::get_commit_diff(&repo, first_oid, Some(&files[0].path), false).await.expect("commit diff");
    assert!(!cdiff.lines.is_empty() || cdiff.is_binary);

    let branches = branch::list_branches(&repo).await.expect("list_branches");
    assert!(branches.iter().any(|b| b.is_current));
}

#[tokio::test]
async fn test_full_git_lifecycle_clone_stage_commit_push_pull_branch() {
    let base = std::env::temp_dir().join(format!("ghd-gtk4-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();

    let src_repo = PathBuf::from(env!("CARGO_MANIFEST_DIR")).parent().unwrap().to_path_buf();
    let bare = base.join("remote.git");
    let work = base.join("work");

    // Create bare remote from this repo, then clone via our git::remote::clone_repo
    runner::run_git(&base, &["clone", "--bare", &src_repo.to_string_lossy(), &bare.to_string_lossy()])
        .await
        .expect("create bare remote");
    remote::clone_repo(&bare.to_string_lossy(), &work, |_| {})
        .await
        .expect("clone_repo");

    runner::run_git(&work, &["config", "user.name", "Test"]).await.unwrap();
    runner::run_git(&work, &["config", "user.email", "test@example.com"]).await.unwrap();

    // Branch creation
    branch::create_branch(&work, "gtk4-test-branch").await.expect("create_branch");
    let st = status::get_status(&work).await.unwrap();
    assert_eq!(st.branch.as_deref(), Some("gtk4-test-branch"));

    // Untracked -> diff -> stage -> unstage -> stage -> commit -> push
    let test_file = work.join("GTK4_TEST.txt");
    std::fs::write(&test_file, "hello gtk4\n").unwrap();

    let st = status::get_status(&work).await.unwrap();
    let f = st.files.iter().find(|f| f.path == "GTK4_TEST.txt").expect("untracked file present");
    let d = diff::get_working_diff(&work, f, false).await.expect("untracked diff");
    assert!(d.lines.iter().any(|l| l.text == "hello gtk4"));

    status::stage_file(&work, "GTK4_TEST.txt").await.expect("stage_file");
    assert!(status::get_status(&work).await.unwrap().files[0].staged);

    status::unstage_file(&work, "GTK4_TEST.txt", true).await.expect("unstage_file");
    assert!(!status::get_status(&work).await.unwrap().files[0].staged);

    status::stage_all(&work).await.expect("stage_all");
    remote::commit(&work, "Test commit from gtk4", "Body text", false).await.expect("commit");

    let mut progress_lines = Vec::new();
    remote::push(&work, "gtk4-test-branch", false, false, |l| progress_lines.push(l))
        .await
        .expect("push new branch");

    let st_after = status::get_status(&work).await.unwrap();
    assert_eq!(st_after.upstream.as_deref(), Some("origin/gtk4-test-branch"));
    assert_eq!(st_after.ahead, 0);

    // Fetch & pull
    remote::fetch(&work, |_| {}).await.expect("fetch");
    remote::pull(&work, |_| {}).await.expect("pull");

    // Switch back to main and delete test branch
    branch::checkout_branch(&work, "main", false).await.expect("checkout main");
    branch::delete_branch(&work, "gtk4-test-branch", true).await.expect("delete_branch");

    let _ = std::fs::remove_dir_all(&base);
}
