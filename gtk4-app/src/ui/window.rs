use crate::app::{
    auth,
    config::AppConfig,
    system,
    watcher::RepoWatcher,
};
use crate::git::{
    branch::{self, BranchInfo},
    diff::{self, FileDiff},
    log::{self, CommitEntry},
    ops,
    patch::{self, HunkAction},
    remote,
    stash,
    status::{self, ChangedFile, RepoOp, StatusResult},
};
use crate::ui::{
    dialogs,
    diff_view::DiffView,
    lists::{ChangesList, CommitFilesList, HistoryList},
    spawn_ui,
    style::{apply_theme, install_css, set_zoom},
};
use gtk4::prelude::*;
use gtk4::{
    gdk, gio, glib, Align, Box as GtkBox, Button, CheckButton, Entry, Label, ListBox, Orientation,
    Paned, Popover, PopoverMenu, ScrolledWindow, SearchEntry, SelectionMode, Separator, Spinner,
    Stack, TextView,
};
use libadwaita as adw;
use libadwaita::prelude::*;
use std::{
    cell::RefCell,
    path::PathBuf,
    rc::Rc,
};

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveTab {
    Changes,
    History,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum NetworkAction {
    Fetch,
    Pull,
    Push,
    Publish,
}

struct AppState {
    config: AppConfig,
    status: StatusResult,
    history: Vec<CommitEntry>,
    history_eof: bool,
    history_loading: bool,
    branches: Vec<BranchInfo>,
    tab: ActiveTab,
    busy: bool,
    watcher: Option<RepoWatcher>,
    pending_action: NetworkAction,
    current_diff: Option<Rc<FileDiff>>,
    last_commit_summary: Option<String>,
}

#[derive(Clone)]
struct UiRefs {
    win: adw::ApplicationWindow,
    state: Rc<RefCell<AppState>>,
    repo_val: Label,
    branch_val: Label,
    net_lbl: Label,
    net_cap: Label,
    net_spin: Spinner,
    net_btn: Button,
    tab_changes: Button,
    tab_history: Button,
    changes_pill: Label,
    left_stack: Stack,
    right_stack: Stack,
    op_banner: GtkBox,
    op_label: Label,
    select_all_cb: CheckButton,
    discard_all_btn: Button,
    changes_list: Rc<ChangesList>,
    history_list: Rc<HistoryList>,
    commit_files_list: Rc<CommitFilesList>,
    commit_head_title: Label,
    commit_head_meta: Label,
    undo_banner: GtkBox,
    undo_label: Label,
    summary_entry: Entry,
    desc_view: TextView,
    amend_cb: CheckButton,
    commit_btn: Button,
    diff_view: Rc<DiffView>,
    commit_diff_view: Rc<DiffView>,
    footer_lbl: Label,
    footer_repo: Label,
}

fn hdr_btn(caption: &str, initial_val: &str) -> (Button, Label, Label) {
    let b = Button::new();
    b.add_css_class("ghd-hdr-btn");
    let row = GtkBox::new(Orientation::Horizontal, 8);
    let col = GtkBox::new(Orientation::Vertical, 0);
    let cap = Label::new(Some(caption));
    cap.set_xalign(0.0);
    cap.add_css_class("cap");
    let val = Label::new(Some(initial_val));
    val.set_xalign(0.0);
    val.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    val.set_max_width_chars(24);
    val.add_css_class("val");
    col.append(&cap);
    col.append(&val);
    let arrow = gtk4::Image::from_icon_name("pan-down-symbolic");
    row.append(&col);
    row.append(&arrow);
    b.set_child(Some(&row));
    (b, cap, val)
}

fn popup_menu_at(parent: &impl IsA<gtk4::Widget>, x: f64, y: f64, items: &[(&str, &str)]) -> PopoverMenu {
    let menu = gio::Menu::new();
    for (label, action) in items {
        menu.append(Some(label), Some(action));
    }
    let pop = PopoverMenu::from_model(Some(&menu));
    pop.set_parent(parent);
    pop.set_has_arrow(false);
    pop.set_pointing_to(Some(&gdk::Rectangle::new(x as i32, y as i32, 1, 1)));
    pop.popup();
    pop
}

pub fn build_ui(app: &adw::Application) {
    let config = AppConfig::load();
    install_css(config.zoom);
    apply_theme(config.theme);

    if let Some(ref u) = config.github_user {
        if let Some(tok) = auth::load_token(u) {
            system::install_credentials(u, &tok);
        }
    }

    let win = adw::ApplicationWindow::builder()
        .application(app)
        .title("GitHub Desktop Lite")
        .default_width(config.window_width)
        .default_height(config.window_height)
        .build();
    win.add_css_class("ghd-window");

    let tv = adw::ToolbarView::new();
    let header = adw::HeaderBar::new();
    header.set_show_title(false);

    // ---- Header Bar Controls --------------------------------------------
    let left_hdr = GtkBox::new(Orientation::Horizontal, 2);
    let (repo_btn, _, repo_val) = hdr_btn("Current repository", "None");
    let (branch_btn, _, branch_val) = hdr_btn("Current branch", "—");

    let net_btn = Button::new();
    net_btn.add_css_class("ghd-hdr-btn");
    let net_row = GtkBox::new(Orientation::Horizontal, 8);
    let net_spin = Spinner::new();
    net_spin.set_visible(false);
    let net_col = GtkBox::new(Orientation::Vertical, 0);
    let net_cap = Label::new(Some("Origin"));
    net_cap.set_xalign(0.0);
    net_cap.add_css_class("cap");
    let net_lbl = Label::new(Some("Fetch origin"));
    net_lbl.set_xalign(0.0);
    net_lbl.add_css_class("val");
    net_col.append(&net_cap);
    net_col.append(&net_lbl);
    net_row.append(&net_spin);
    net_row.append(&net_col);
    net_btn.set_child(Some(&net_row));

    let vsep1 = GtkBox::new(Orientation::Vertical, 0);
    vsep1.add_css_class("ghd-vsep");
    let vsep2 = GtkBox::new(Orientation::Vertical, 0);
    vsep2.add_css_class("ghd-vsep");

    left_hdr.append(&repo_btn);
    left_hdr.append(&vsep1);
    left_hdr.append(&branch_btn);
    left_hdr.append(&vsep2);
    left_hdr.append(&net_btn);
    header.pack_start(&left_hdr);

    let right_hdr = GtkBox::new(Orientation::Horizontal, 4);
    let refresh_btn = Button::from_icon_name("view-refresh-symbolic");
    refresh_btn.set_tooltip_text(Some("Refresh (F5)"));
    let menu_btn = gtk4::MenuButton::new();
    menu_btn.set_icon_name("open-menu-symbolic");
    menu_btn.set_tooltip_text(Some("Application menu"));

    let app_menu = gio::Menu::new();
    let s1 = gio::Menu::new();
    s1.append(Some("Add local repository…"), Some("win.add-repo"));
    s1.append(Some("Clone repository…"), Some("win.clone-repo"));
    s1.append(Some("New repository…"), Some("win.new-repo"));
    app_menu.append_section(None, &s1);
    let s2 = gio::Menu::new();
    s2.append(Some("Stash all changes"), Some("win.stash-all"));
    s2.append(Some("View stashed changes…"), Some("win.view-stashes"));
    s2.append(Some("Discard all changes…"), Some("win.discard-all"));
    s2.append(Some("Force push…"), Some("win.force-push"));
    app_menu.append_section(None, &s2);
    let s3 = gio::Menu::new();
    s3.append(Some("Open in terminal"), Some("win.open-terminal"));
    s3.append(Some("Open in editor"), Some("win.open-editor"));
    s3.append(Some("Show in file manager"), Some("win.open-folder"));
    s3.append(Some("View on GitHub"), Some("win.view-github"));
    s3.append(Some("Repository settings…"), Some("win.repo-settings"));
    app_menu.append_section(None, &s3);
    let s4 = gio::Menu::new();
    s4.append(Some("Zoom in"), Some("win.zoom-in"));
    s4.append(Some("Zoom out"), Some("win.zoom-out"));
    s4.append(Some("Reset zoom"), Some("win.zoom-reset"));
    s4.append(Some("Preferences…"), Some("win.prefs"));
    s4.append(Some("Keyboard shortcuts"), Some("win.shortcuts"));
    s4.append(Some("About GitHub Desktop Lite"), Some("win.about"));
    app_menu.append_section(None, &s4);
    menu_btn.set_menu_model(Some(&app_menu));

    right_hdr.append(&refresh_btn);
    right_hdr.append(&menu_btn);
    header.pack_end(&right_hdr);
    tv.add_top_bar(&header);

    // ---- Main Content ---------------------------------------------------
    let root = GtkBox::new(Orientation::Vertical, 0);
    root.add_css_class("ghd-root");

    let paned = Paned::new(Orientation::Horizontal);
    paned.set_vexpand(true);
    paned.set_position(config.sidebar_width);

    // ---- Sidebar --------------------------------------------------------
    let sidebar = GtkBox::new(Orientation::Vertical, 0);
    sidebar.add_css_class("ghd-sidebar");
    sidebar.set_size_request(260, -1);

    let tab_bar = GtkBox::new(Orientation::Horizontal, 0);
    tab_bar.set_homogeneous(true);
    tab_bar.add_css_class("ghd-tabs");

    let tab_changes = Button::new();
    tab_changes.add_css_class("ghd-tab");
    tab_changes.add_css_class("active");
    let tc_box = GtkBox::new(Orientation::Horizontal, 6);
    tc_box.set_halign(Align::Center);
    let tc_lbl = Label::new(Some("Changes"));
    let changes_pill = Label::new(Some("0"));
    changes_pill.add_css_class("ghd-pill");
    changes_pill.set_visible(false);
    tc_box.append(&tc_lbl);
    tc_box.append(&changes_pill);
    tab_changes.set_child(Some(&tc_box));

    let tab_history = Button::with_label("History");
    tab_history.add_css_class("ghd-tab");
    tab_bar.append(&tab_changes);
    tab_bar.append(&tab_history);
    sidebar.append(&tab_bar);

    // Repo operation banner (merge / rebase / cherry-pick / revert in progress)
    let op_banner = GtkBox::new(Orientation::Horizontal, 6);
    op_banner.add_css_class("ghd-notice");
    op_banner.set_visible(false);
    let op_label = Label::new(None);
    op_label.set_xalign(0.0);
    op_label.set_hexpand(true);
    let op_continue = Button::with_label("Continue");
    op_continue.add_css_class("ghd-hunk-btn");
    let op_abort = Button::with_label("Abort");
    op_abort.add_css_class("ghd-hunk-btn");
    op_abort.add_css_class("destructive-action");
    op_banner.append(&op_label);
    op_banner.append(&op_continue);
    op_banner.append(&op_abort);
    sidebar.append(&op_banner);

    // Changes view (left_stack child 0)
    let changes_pane = GtkBox::new(Orientation::Vertical, 0);
    let sa_row = GtkBox::new(Orientation::Horizontal, 6);
    sa_row.add_css_class("ghd-selectall");
    let select_all_cb = CheckButton::with_label("0 changed files");
    select_all_cb.add_css_class("ghd-check");
    select_all_cb.set_hexpand(true);
    let discard_all_btn = Button::with_label("Discard");
    discard_all_btn.add_css_class("flat");
    discard_all_btn.add_css_class("ghd-linkbtn");
    discard_all_btn.set_sensitive(false);
    sa_row.append(&select_all_cb);
    sa_row.append(&discard_all_btn);
    changes_pane.append(&sa_row);

    let changes_scroll = ScrolledWindow::new();
    changes_scroll.set_vexpand(true);
    changes_scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);

    // Commit box
    let commit_box = GtkBox::new(Orientation::Vertical, 8);
    commit_box.add_css_class("ghd-commit-box");

    let undo_banner = GtkBox::new(Orientation::Horizontal, 8);
    undo_banner.add_css_class("ghd-undo");
    undo_banner.set_visible(false);
    let undo_label = Label::new(None);
    undo_label.set_xalign(0.0);
    undo_label.set_hexpand(true);
    undo_label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
    let undo_btn = Button::with_label("Undo");
    undo_btn.add_css_class("ghd-linkbtn");
    undo_banner.append(&undo_label);
    undo_banner.append(&undo_btn);
    commit_box.append(&undo_banner);

    let summary_entry = Entry::new();
    summary_entry.set_placeholder_text(Some("Summary (required)"));
    let desc_view = TextView::new();
    desc_view.set_wrap_mode(gtk4::WrapMode::WordChar);
    desc_view.set_height_request(62);
    let desc_scroll = ScrolledWindow::new();
    desc_scroll.set_child(Some(&desc_view));
    let commit_footer = GtkBox::new(Orientation::Horizontal, 8);
    let amend_cb = CheckButton::with_label("Amend");
    let commit_btn = Button::with_label("Commit");
    commit_btn.set_hexpand(true);
    commit_btn.add_css_class("ghd-primary");
    commit_btn.set_sensitive(false);
    commit_footer.append(&amend_cb);
    commit_footer.append(&commit_btn);

    commit_box.append(&summary_entry);
    commit_box.append(&desc_scroll);
    commit_box.append(&commit_footer);

    // Placeholder; list views are created right after UiRefs callbacks
    let left_stack = Stack::new();
    left_stack.set_vexpand(true);

    // ---- Right side: Changes Diff vs History Commit Viewer -------------
    let right_stack = Stack::new();
    right_stack.set_vexpand(true);
    right_stack.set_hexpand(true);

    let hist_detail = GtkBox::new(Orientation::Vertical, 0);
    let commit_head = GtkBox::new(Orientation::Vertical, 2);
    commit_head.add_css_class("ghd-commit-head");
    let commit_head_title = Label::new(Some("Select a commit"));
    commit_head_title.set_xalign(0.0);
    commit_head_title.set_wrap(true);
    commit_head_title.add_css_class("ghd-commit-title");
    let commit_head_meta = Label::new(None);
    commit_head_meta.set_xalign(0.0);
    commit_head_meta.add_css_class("ghd-dim");
    commit_head_meta.add_css_class("ghd-small");
    commit_head.append(&commit_head_title);
    commit_head.append(&commit_head_meta);
    hist_detail.append(&commit_head);

    let hist_paned = Paned::new(Orientation::Horizontal);
    hist_paned.set_vexpand(true);
    hist_paned.set_position(250);
    let cfiles_scroll = ScrolledWindow::new();
    cfiles_scroll.add_css_class("ghd-files-panel");
    cfiles_scroll.set_hscrollbar_policy(gtk4::PolicyType::Never);
    hist_paned.set_start_child(Some(&cfiles_scroll));
    hist_paned.set_resize_start_child(false);
    hist_detail.append(&hist_paned);

    // ---- Footer ---------------------------------------------------------
    let footer = GtkBox::new(Orientation::Horizontal, 12);
    footer.add_css_class("ghd-footer");
    let footer_lbl = Label::new(Some("Ready"));
    footer_lbl.set_xalign(0.0);
    footer_lbl.set_hexpand(true);
    footer_lbl.add_css_class("ghd-dim");
    let footer_repo = Label::new(None);
    footer_repo.add_css_class("ghd-dim");
    footer_repo.add_css_class("ghd-mono");
    footer_repo.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
    footer.append(&footer_lbl);
    footer.append(&footer_repo);

    // State
    let init_ws = config.hide_whitespace;
    let state = Rc::new(RefCell::new(AppState {
        config,
        status: StatusResult::default(),
        history: Vec::new(),
        history_eof: false,
        history_loading: false,
        branches: Vec::new(),
        tab: ActiveTab::Changes,
        busy: false,
        watcher: None,
        pending_action: NetworkAction::Fetch,
        current_diff: None,
        last_commit_summary: None,
    }));

    // Build shared UI struct using deferred callbacks via Rc<RefCell<Option<UiRefs>>>
    let ui_slot: Rc<RefCell<Option<UiRefs>>> = Rc::new(RefCell::new(None));

    let on_hunk = {
        let slot = ui_slot.clone();
        Rc::new(move |hunk_idx: usize, action: HunkAction| {
            let Some(ui) = slot.borrow().clone() else { return };
            let (repo, diff_opt) = {
                let s = ui.state.borrow();
                (s.config.selected_repo.clone(), s.current_diff.clone())
            };
            let (Some(repo), Some(diff)) = (repo, diff_opt) else { return };
            let Some(patch_str) = diff.patch_for_hunk(hunk_idx) else { return };
            let run = move || {
                let ui2 = ui.clone();
                spawn_ui(
                    async move { patch::apply_patch(&PathBuf::from(&repo), &patch_str, action).await },
                    move |res| {
                        if let Err(e) = res {
                            dialogs::show_error(&ui2.win, "Patch failed", &e.message);
                        }
                        refresh_repo(&ui2, false);
                    },
                );
            };
            if action == HunkAction::Discard {
                let ui_c = slot.borrow().clone().unwrap();
                dialogs::confirm_action(
                    &ui_c.win,
                    "Discard hunk?",
                    "This will permanently revert the changes in this hunk.",
                    "Discard hunk",
                    true,
                    run,
                );
            } else {
                run();
            }
        })
    };

    let on_ws = {
        let slot = ui_slot.clone();
        Rc::new(move |hide: bool| {
            let Some(ui) = slot.borrow().clone() else { return };
            {
                let mut s = ui.state.borrow_mut();
                s.config.hide_whitespace = hide;
                s.config.save();
            }
            ui.diff_view.set_whitespace_toggle(hide);
            ui.commit_diff_view.set_whitespace_toggle(hide);
            load_selected_diff(&ui);
        })
    };

    let diff_view = DiffView::new(on_hunk.clone(), on_ws.clone());
    let commit_diff_view = DiffView::new(Rc::new(|_, _| {}), on_ws);
    diff_view.set_whitespace_toggle(init_ws);
    commit_diff_view.set_whitespace_toggle(init_ws);

    let on_toggle = {
        let slot = ui_slot.clone();
        Rc::new(move |f: &ChangedFile, want: bool| {
            let Some(ui) = slot.borrow().clone() else { return };
            let (repo, has_head) = {
                let s = ui.state.borrow();
                (s.config.selected_repo.clone(), s.status.head_oid.is_some())
            };
            let Some(repo) = repo else { return };
            let path = f.path.clone();
            spawn_ui(
                async move {
                    if want {
                        status::stage_file(&PathBuf::from(&repo), &path).await
                    } else {
                        status::unstage_file(&PathBuf::from(&repo), &path, has_head).await
                    }
                },
                move |res| {
                    if let Err(e) = res {
                        dialogs::show_error(&ui.win, "Git stage error", &e.message);
                    }
                    refresh_repo(&ui, false);
                },
            );
        })
    };

    let on_file_ctx = {
        let slot = ui_slot.clone();
        Rc::new(move |f: &ChangedFile, w: &gtk4::Widget, x: f64, y: f64| {
            let Some(ui) = slot.borrow().clone() else { return };
            ui.changes_list.select_path(&f.path);
            let mut items = vec![
                ("Discard changes…", "win.ctx-discard"),
                ("Ignore in .gitignore", "win.ctx-ignore"),
                ("Open in editor", "win.ctx-open-editor"),
                ("Show in file manager", "win.ctx-show-fm"),
                ("Copy file path", "win.ctx-copy-path"),
            ];
            if f.staged {
                items.insert(0, ("Unstage file", "win.ctx-unstage"));
            } else {
                items.insert(0, ("Stage file", "win.ctx-stage"));
            }
            popup_menu_at(w, x, y, &items);
        })
    };

    let on_commit_ctx = {
        let slot = ui_slot.clone();
        Rc::new(move |_c: &CommitEntry, w: &gtk4::Widget, x: f64, y: f64| {
            let Some(_ui) = slot.borrow().clone() else { return };
            popup_menu_at(
                w,
                x,
                y,
                &[
                    ("Create branch from commit…", "win.ctx-branch-commit"),
                    ("Cherry-pick commit…", "win.ctx-cherry-pick"),
                    ("Revert changes in commit", "win.ctx-revert-commit"),
                    ("Reset to here (soft)", "win.ctx-reset-soft"),
                    ("Reset to here (hard)…", "win.ctx-reset-hard"),
                    ("Copy SHA", "win.ctx-copy-sha"),
                ],
            );
        })
    };

    let changes_list = ChangesList::new(on_toggle, on_file_ctx);
    let history_list = HistoryList::new(on_commit_ctx);
    let commit_files_list = CommitFilesList::new();

    changes_scroll.set_child(Some(&changes_list.view));
    changes_pane.append(&changes_scroll);
    changes_pane.append(&commit_box);
    left_stack.add_named(&changes_pane, Some("changes"));
    left_stack.add_named(&history_list.scroller, Some("history"));
    left_stack.set_visible_child_name("changes");
    sidebar.append(&left_stack);

    cfiles_scroll.set_child(Some(&commit_files_list.view));
    hist_paned.set_end_child(Some(&commit_diff_view.root));
    right_stack.add_named(&diff_view.root, Some("changes"));
    right_stack.add_named(&hist_detail, Some("history"));
    right_stack.set_visible_child_name("changes");

    paned.set_start_child(Some(&sidebar));
    paned.set_end_child(Some(&right_stack));
    paned.set_resize_start_child(false);
    paned.set_shrink_start_child(false);
    root.append(&paned);
    root.append(&footer);

    tv.set_content(Some(&root));
    win.set_content(Some(&tv));

    let ui = UiRefs {
        win: win.clone(),
        state: state.clone(),
        repo_val,
        branch_val,
        net_lbl,
        net_cap,
        net_spin,
        net_btn: net_btn.clone(),
        tab_changes: tab_changes.clone(),
        tab_history: tab_history.clone(),
        changes_pill,
        left_stack,
        right_stack,
        op_banner,
        op_label,
        select_all_cb: select_all_cb.clone(),
        discard_all_btn: discard_all_btn.clone(),
        changes_list: changes_list.clone(),
        history_list: history_list.clone(),
        commit_files_list: commit_files_list.clone(),
        commit_head_title,
        commit_head_meta,
        undo_banner,
        undo_label,
        summary_entry: summary_entry.clone(),
        desc_view: desc_view.clone(),
        amend_cb: amend_cb.clone(),
        commit_btn: commit_btn.clone(),
        diff_view,
        commit_diff_view,
        footer_lbl,
        footer_repo,
    };
    *ui_slot.borrow_mut() = Some(ui.clone());

    // ---- Core helpers ---------------------------------------------------
    fn update_commit_ui(ui: &UiRefs) {
        let st = ui.state.borrow();
        let has_staged = st.status.files.iter().any(|f| f.staged);
        let has_sum = !ui.summary_entry.text().trim().is_empty();
        let amend = ui.amend_cb.is_active();
        ui.commit_btn.set_sensitive(!st.busy && (has_staged || amend) && has_sum);
        let br = st.status.branch.as_deref().unwrap_or("HEAD");
        ui.commit_btn.set_label(&format!("Commit to {br}"));

        let show_undo = st.last_commit_summary.is_some() && st.status.head_oid.is_some();
        ui.undo_banner.set_visible(show_undo);
        if let Some(ref s) = st.last_commit_summary {
            ui.undo_label.set_text(&format!("Committed: {s}"));
        }
    }

    fn update_toolbar(ui: &UiRefs) {
        let mut st = ui.state.borrow_mut();
        let repo_path = st.config.selected_repo.clone();
        let repo_name = repo_path
            .as_deref()
            .and_then(|p| PathBuf::from(p).file_name().map(|n| n.to_string_lossy().to_string()))
            .unwrap_or_else(|| "None".to_string());
        ui.repo_val.set_text(&repo_name);
        ui.footer_repo.set_text(repo_path.as_deref().unwrap_or(""));

        let br = st.status.branch.as_deref().unwrap_or("—");
        ui.branch_val.set_text(br);

        let (act, cap, val) = if st.status.upstream.is_none() && st.status.branch.is_some() {
            (NetworkAction::Publish, "Remote", "Publish branch".to_string())
        } else if st.status.behind > 0 {
            (NetworkAction::Pull, "Origin", format!("Pull origin (↓{})", st.status.behind))
        } else if st.status.ahead > 0 {
            (NetworkAction::Push, "Origin", format!("Push origin (↑{})", st.status.ahead))
        } else {
            (NetworkAction::Fetch, "Origin", "Fetch origin".to_string())
        };
        st.pending_action = act;
        if !st.busy {
            ui.net_cap.set_text(cap);
            ui.net_lbl.set_text(&val);
        }
        ui.net_btn.set_sensitive(!st.busy && repo_path.is_some());
    }

    fn update_changes_header(ui: &UiRefs) {
        let st = ui.state.borrow();
        let total = st.status.files.len();
        let staged = st.status.files.iter().filter(|f| f.staged && !f.unstaged).count();
        let partial = st.status.files.iter().filter(|f| f.staged && f.unstaged).count();

        ui.changes_pill.set_text(&total.to_string());
        ui.changes_pill.set_visible(total > 0);
        ui.select_all_cb.set_label(Some(&format!("{total} changed files")));
        ui.select_all_cb.set_inconsistent(false);
        ui.select_all_cb.set_active(total > 0 && staged == total);
        ui.select_all_cb.set_inconsistent(partial > 0 || (staged > 0 && staged < total));
        ui.discard_all_btn.set_sensitive(total > 0);

        match st.status.op {
            RepoOp::None => ui.op_banner.set_visible(false),
            op => {
                ui.op_banner.set_visible(true);
                let name = match op {
                    RepoOp::Merge => "Merge in progress",
                    RepoOp::Rebase => "Rebase in progress",
                    RepoOp::CherryPick => "Cherry-pick in progress",
                    RepoOp::Revert => "Revert in progress",
                    RepoOp::None => "",
                };
                ui.op_label.set_text(name);
            }
        }
    }

    fn load_selected_diff(ui: &UiRefs) {
        let (repo_opt, hide_ws, tab) = {
            let s = ui.state.borrow();
            (s.config.selected_repo.clone(), s.config.hide_whitespace, s.tab)
        };
        let Some(repo) = repo_opt else {
            ui.diff_view.show_empty("folder-symbolic", "No repository", "Add or clone a repository from the top bar.");
            return;
        };
        let repo_pb = PathBuf::from(&repo);

        match tab {
            ActiveTab::Changes => {
                let Some(file) = ui.changes_list.selected_file() else {
                    if ui.changes_list.len() == 0 {
                        ui.diff_view.show_empty("emblem-ok-symbolic", "No local changes", "Your working tree is clean.");
                    } else {
                        ui.diff_view.show_empty("document-edit-symbolic", "No file selected", "Select a file on the left to inspect its diff.");
                    }
                    return;
                };
                let key = format!("work:{}:{}:{}:{}", file.path, file.staged, file.unstaged, hide_ws);
                let title = file.path.clone();
                let ui2 = ui.clone();
                spawn_ui(
                    async move { diff::get_working_diff(&repo_pb, &file, hide_ws).await },
                    move |res| match res {
                        Ok(d) => {
                            let rc = Rc::new(d);
                            ui2.state.borrow_mut().current_diff = Some(rc.clone());
                            ui2.diff_view.show_diff(&key, &title, rc);
                        }
                        Err(e) => ui2.diff_view.show_empty("dialog-error-symbolic", "Diff error", &e.message),
                    },
                );
            }
            ActiveTab::History => {
                let Some(commit) = ui.history_list.selected() else { return };
                let Some(file) = ui.commit_files_list.selected() else { return };
                let oid = commit.oid.clone();
                let path = file.path.clone();
                let path_c = path.clone();
                let key = format!("commit:{oid}:{path}:{hide_ws}");
                let ui2 = ui.clone();
                spawn_ui(
                    async move { diff::get_commit_diff(&repo_pb, &oid, Some(&path_c), hide_ws).await },
                    move |res| match res {
                        Ok(d) => ui2.commit_diff_view.show_diff(&key, &path, Rc::new(d)),
                        Err(e) => ui2.commit_diff_view.show_empty("dialog-error-symbolic", "Diff error", &e.message),
                    },
                );
            }
        }
    }

    fn load_commit_details(ui: &UiRefs) {
        let Some(c) = ui.history_list.selected() else {
            ui.commit_head_title.set_text("Select a commit");
            ui.commit_head_meta.set_text("");
            ui.commit_files_list.set_files(vec![]);
            ui.commit_diff_view.show_empty("view-list-symbolic", "No commit selected", "Select a commit to inspect its files.");
            return;
        };
        ui.commit_head_title.set_text(&c.summary);
        let mut meta = format!("{}  ·  {} ({})  ·  {}", c.short_oid, c.author, c.date_abs, c.date_relative);
        if !c.body.is_empty() {
            meta.push_str(&format!("\n\n{}", c.body));
        }
        ui.commit_head_meta.set_text(&meta);

        let Some(repo) = ui.state.borrow().config.selected_repo.clone() else { return };
        let oid = c.oid.clone();
        let ui2 = ui.clone();
        spawn_ui(
            async move { log::get_commit_files(&PathBuf::from(&repo), &oid).await },
            move |res| match res {
                Ok(files) => {
                    ui2.commit_files_list.set_files(files);
                    ui2.commit_files_list.selection.set_selected(0);
                    load_selected_diff(&ui2);
                }
                Err(e) => ui2.commit_diff_view.show_empty("dialog-error-symbolic", "Error", &e.message),
            },
        );
    }

    fn refresh_repo(ui: &UiRefs, include_history: bool) {
        let repo_opt = ui.state.borrow().config.selected_repo.clone();
        let Some(repo) = repo_opt else {
            update_toolbar(ui);
            ui.changes_list.set_files(&[]);
            update_changes_header(ui);
            ui.diff_view.show_empty("folder-symbolic", "Welcome to GitHub Desktop Lite", "Add a local repository or clone one from the top bar.");
            return;
        };
        let ui2 = ui.clone();
        let repo_pb = PathBuf::from(&repo);
        spawn_ui(
            async move {
                let (st, br, hist) = tokio::join!(
                    status::get_status(&repo_pb),
                    branch::list_branches(&repo_pb),
                    async {
                        if include_history {
                            Some(log::get_history(&repo_pb, 0, 100).await)
                        } else {
                            None
                        }
                    }
                );
                (st, br.unwrap_or_default(), hist)
            },
            move |(st_res, br, hist_opt)| match st_res {
                Ok(st) => {
                    let changed;
                    let hist_updated;
                    {
                        let mut s = ui2.state.borrow_mut();
                        changed = s.status != st;
                        s.status = st;
                        s.branches = br;
                        if let Some(Ok(h)) = hist_opt {
                            s.history_eof = h.len() < 100;
                            s.history = h;
                            hist_updated = Some(s.history.clone());
                        } else {
                            hist_updated = None;
                        }
                    }
                    if let Some(h) = hist_updated {
                        ui2.history_list.set_commits(h);
                        if ui2.history_list.selected().is_none() {
                            ui2.history_list.select_first();
                        }
                    }
                    update_toolbar(&ui2);
                    let files = ui2.state.borrow().status.files.clone();
                    let list_changed = ui2.changes_list.set_files(&files);
                    update_changes_header(&ui2);
                    update_commit_ui(&ui2);
                    if ui2.changes_list.selected_file().is_none() && ui2.changes_list.len() > 0 {
                        ui2.changes_list.select_first();
                    } else if (changed || list_changed) && ui2.state.borrow().tab == ActiveTab::Changes {
                        load_selected_diff(&ui2);
                    }
                }
                Err(e) => ui2.footer_lbl.set_text(&format!("Status error: {}", e.message)),
            },
        );
    }

    fn attach_watcher(ui: &UiRefs) {
        ui.state.borrow_mut().watcher = None;
        let Some(repo) = ui.state.borrow().config.selected_repo.clone() else { return };
        let (tx, mut rx) = tokio::sync::mpsc::unbounded_channel::<()>();
        let ui2 = ui.clone();
        glib::MainContext::default().spawn_local(async move {
            while rx.recv().await.is_some() {
                refresh_repo(&ui2, false);
            }
        });
        let w = RepoWatcher::start(&PathBuf::from(repo), move || {
            let _ = tx.send(());
        });
        ui.state.borrow_mut().watcher = w;
    }

    fn select_repo(ui: &UiRefs, path: &str) {
        {
            let mut s = ui.state.borrow_mut();
            s.config.add_repo(path);
            s.last_commit_summary = None;
            s.history.clear();
            s.history_eof = false;
        }
        attach_watcher(ui);
        refresh_repo(ui, true);
    }

    fn switch_tab(ui: &UiRefs, tab: ActiveTab) {
        ui.state.borrow_mut().tab = tab;
        match tab {
            ActiveTab::Changes => {
                ui.tab_changes.add_css_class("active");
                ui.tab_history.remove_css_class("active");
                ui.left_stack.set_visible_child_name("changes");
                ui.right_stack.set_visible_child_name("changes");
                load_selected_diff(ui);
            }
            ActiveTab::History => {
                ui.tab_history.add_css_class("active");
                ui.tab_changes.remove_css_class("active");
                ui.left_stack.set_visible_child_name("history");
                ui.right_stack.set_visible_child_name("history");
                if ui.history_list.len() == 0 {
                    refresh_repo(ui, true);
                } else {
                    load_commit_details(ui);
                }
            }
        }
    }

    fn run_network(ui: &UiRefs, act: NetworkAction, force: bool) {
        let (repo_opt, branch, has_up, busy) = {
            let s = ui.state.borrow();
            (
                s.config.selected_repo.clone(),
                s.status.branch.clone(),
                s.status.upstream.is_some(),
                s.busy,
            )
        };
        if busy {
            return;
        }
        let Some(repo) = repo_opt else { return };
        ui.state.borrow_mut().busy = true;
        ui.net_spin.set_visible(true);
        ui.net_spin.start();
        ui.net_btn.set_sensitive(false);
        ui.net_lbl.set_text(match act {
            NetworkAction::Fetch => "Fetching…",
            NetworkAction::Pull => "Pulling…",
            NetworkAction::Push | NetworkAction::Publish => if force { "Force pushing…" } else { "Pushing…" },
        });
        let (ptx, mut prx) = tokio::sync::mpsc::unbounded_channel::<String>();
        let ui_p = ui.clone();
        glib::MainContext::default().spawn_local(async move {
            while let Some(l) = prx.recv().await {
                ui_p.footer_lbl.set_text(&l);
            }
        });
        let ui2 = ui.clone();
        spawn_ui(
            async move {
                let pb = PathBuf::from(&repo);
                let on_p = |l: String| {
                    let _ = ptx.send(l);
                };
                match act {
                    NetworkAction::Fetch => remote::fetch(&pb, on_p).await,
                    NetworkAction::Pull => remote::pull(&pb, on_p).await,
                    NetworkAction::Push | NetworkAction::Publish => {
                        remote::push(&pb, branch.as_deref().unwrap_or("main"), has_up, force, on_p).await
                    }
                }
            },
            move |res| {
                ui2.state.borrow_mut().busy = false;
                ui2.net_spin.stop();
                ui2.net_spin.set_visible(false);
                match res {
                    Ok(()) => ui2.footer_lbl.set_text("Done"),
                    Err(e) => {
                        ui2.footer_lbl.set_text("Remote operation failed");
                        dialogs::show_error(&ui2.win, "Git remote error", &e.message);
                    }
                }
                refresh_repo(&ui2, true);
            },
        );
    }

    // ---- List Selection & Pagination ------------------------------------
    {
        let ui_c = ui.clone();
        changes_list.selection.connect_selected_notify(move |_| {
            if !ui_c.changes_list.is_silent() {
                load_selected_diff(&ui_c);
            }
        });
    }
    {
        let ui_c = ui.clone();
        history_list.selection.connect_selected_notify(move |_| {
            if !ui_c.history_list.is_silent() {
                load_commit_details(&ui_c);
            }
        });
    }
    {
        let ui_c = ui.clone();
        commit_files_list.selection.connect_selected_notify(move |_| {
            if !ui_c.commit_files_list.is_silent() {
                load_selected_diff(&ui_c);
            }
        });
    }
    // Load more history when scrolling near the bottom.
    {
        let ui_c = ui.clone();
        let adj = history_list.scroller.vadjustment();
        adj.connect_value_changed(move |a| {
            if a.upper() - (a.value() + a.page_size()) > 220.0 {
                return;
            }
            let (repo_opt, skip, eof, loading) = {
                let s = ui_c.state.borrow();
                (s.config.selected_repo.clone(), s.history.len(), s.history_eof, s.history_loading)
            };
            if eof || loading || skip == 0 {
                return;
            }
            let Some(repo) = repo_opt else { return };
            ui_c.state.borrow_mut().history_loading = true;
            let ui2 = ui_c.clone();
            spawn_ui(
                async move { log::get_history(&PathBuf::from(&repo), skip, 100).await },
                move |res| {
                    let mut s = ui2.state.borrow_mut();
                    s.history_loading = false;
                    if let Ok(more) = res {
                        s.history_eof = more.len() < 100;
                        s.history.extend(more);
                        ui2.history_list.set_commits(s.history.clone());
                    }
                },
            );
        });
    }

    // ---- Tabs -----------------------------------------------------------
    {
        let u = ui.clone();
        tab_changes.connect_clicked(move |_| switch_tab(&u, ActiveTab::Changes));
        let u = ui.clone();
        tab_history.connect_clicked(move |_| switch_tab(&u, ActiveTab::History));
    }

    // ---- Select-all / Discard / Op banner -------------------------------
    {
        let ui_c = ui.clone();
        select_all_cb.connect_toggled(move |c| {
            let st = ui_c.state.borrow();
            let Some(repo) = st.config.selected_repo.clone() else { return };
            let total = st.status.files.len();
            let staged = st.status.files.iter().filter(|f| f.staged && !f.unstaged).count();
            let want = c.is_active();
            if total == 0 || (want && staged == total) || (!want && staged == 0 && !c.is_inconsistent()) {
                return;
            }
            let has_head = st.status.head_oid.is_some();
            drop(st);
            let ui2 = ui_c.clone();
            spawn_ui(
                async move {
                    if want {
                        status::stage_all(&PathBuf::from(&repo)).await
                    } else {
                        status::unstage_all(&PathBuf::from(&repo), has_head).await
                    }
                },
                move |_| refresh_repo(&ui2, false),
            );
        });
    }
    {
        let ui_c = ui.clone();
        discard_all_btn.connect_clicked(move |_| {
            let Some(f) = ui_c.changes_list.selected_file() else { return };
            let Some(repo) = ui_c.state.borrow().config.selected_repo.clone() else { return };
            let ui2 = ui_c.clone();
            dialogs::confirm_action(
                &ui_c.win,
                "Discard changes?",
                &format!("Are you sure you want to discard all changes to '{}'?", f.path),
                "Discard changes",
                true,
                move || {
                    spawn_ui(
                        async move { status::discard_file(&PathBuf::from(&repo), &f).await },
                        move |res| {
                            if let Err(e) = res {
                                dialogs::show_error(&ui2.win, "Discard failed", &e.message);
                            }
                            refresh_repo(&ui2, false);
                        },
                    );
                },
            );
        });
    }
    {
        let ui_c = ui.clone();
        op_continue.connect_clicked(move |_| {
            let (repo, op) = {
                let s = ui_c.state.borrow();
                (s.config.selected_repo.clone(), s.status.op)
            };
            let Some(repo) = repo else { return };
            let ui2 = ui_c.clone();
            spawn_ui(async move { ops::continue_operation(&PathBuf::from(&repo), op).await }, move |res| {
                if let Err(e) = res {
                    dialogs::show_error(&ui2.win, "Could not continue", &e.message);
                }
                refresh_repo(&ui2, true);
            });
        });
        let ui_c = ui.clone();
        op_abort.connect_clicked(move |_| {
            let (repo, op) = {
                let s = ui_c.state.borrow();
                (s.config.selected_repo.clone(), s.status.op)
            };
            let Some(repo) = repo else { return };
            let ui2 = ui_c.clone();
            spawn_ui(async move { ops::abort_operation(&PathBuf::from(&repo), op).await }, move |res| {
                if let Err(e) = res {
                    dialogs::show_error(&ui2.win, "Could not abort", &e.message);
                }
                refresh_repo(&ui2, true);
            });
        });
    }

    // ---- Commit & Undo --------------------------------------------------
    {
        let u = ui.clone();
        summary_entry.connect_changed(move |_| update_commit_ui(&u));
        let u = ui.clone();
        amend_cb.connect_toggled(move |_| update_commit_ui(&u));
    }
    let do_commit = {
        let ui_c = ui.clone();
        Rc::new(move || {
            let summary = ui_c.summary_entry.text().trim().to_string();
            if summary.is_empty() {
                return;
            }
            let buf = ui_c.desc_view.buffer();
            let desc = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
            let amend = ui_c.amend_cb.is_active();
            let Some(repo) = ui_c.state.borrow().config.selected_repo.clone() else { return };
            ui_c.state.borrow_mut().busy = true;
            update_commit_ui(&ui_c);
            let sum_saved = summary.clone();
            let ui2 = ui_c.clone();
            spawn_ui(
                async move { remote::commit(&PathBuf::from(&repo), &summary, &desc, amend).await },
                move |res| {
                    ui2.state.borrow_mut().busy = false;
                    match res {
                        Ok(()) => {
                            ui2.summary_entry.set_text("");
                            ui2.desc_view.buffer().set_text("");
                            ui2.amend_cb.set_active(false);
                            ui2.state.borrow_mut().last_commit_summary = Some(sum_saved);
                            ui2.footer_lbl.set_text("Committed changes");
                        }
                        Err(e) => dialogs::show_error(&ui2.win, "Commit failed", &e.message),
                    }
                    refresh_repo(&ui2, true);
                },
            );
        })
    };
    {
        let dc = do_commit.clone();
        commit_btn.connect_clicked(move |_| dc());
        let dc = do_commit.clone();
        summary_entry.connect_activate(move |_| dc());
    }
    {
        let ui_c = ui.clone();
        undo_btn.connect_clicked(move |_| {
            let Some(repo) = ui_c.state.borrow().config.selected_repo.clone() else { return };
            let ui2 = ui_c.clone();
            spawn_ui(async move { ops::undo_last_commit(&PathBuf::from(&repo)).await }, move |res| {
                match res {
                    Ok((sum, body)) => {
                        ui2.state.borrow_mut().last_commit_summary = None;
                        ui2.summary_entry.set_text(&sum);
                        ui2.desc_view.buffer().set_text(&body);
                        ui2.footer_lbl.set_text("Undid last commit");
                    }
                    Err(e) => dialogs::show_error(&ui2.win, "Undo failed", &e.message),
                }
                refresh_repo(&ui2, true);
            });
        });
    }

    // ---- Network & Refresh ----------------------------------------------
    {
        let ui_c = ui.clone();
        net_btn.connect_clicked(move |_| {
            let act = ui_c.state.borrow().pending_action;
            run_network(&ui_c, act, false);
        });
        let ui_c = ui.clone();
        refresh_btn.connect_clicked(move |_| refresh_repo(&ui_c, true));
    }

    // ---- Repository Popover ---------------------------------------------
    let open_repo_pop = {
        let ui_c = ui.clone();
        let rb = repo_btn.clone();
        Rc::new(move || {
            let pop = Popover::new();
            pop.add_css_class("ghd-pop");
            pop.set_parent(&rb);

            let box_v = GtkBox::new(Orientation::Vertical, 4);
            box_v.set_width_request(310);
            box_v.set_margin_top(8);
            box_v.set_margin_bottom(8);
            box_v.set_margin_start(8);
            box_v.set_margin_end(8);

            let search = SearchEntry::new();
            search.set_placeholder_text(Some("Filter repositories"));
            box_v.append(&search);

            let repos = ui_c.state.borrow().config.repositories.clone();
            let cur = ui_c.state.borrow().config.selected_repo.clone();
            let list = ListBox::new();
            list.set_selection_mode(SelectionMode::None);
            list.add_css_class("ghd-pop-list");
            for r in &repos {
                let row = GtkBox::new(Orientation::Vertical, 1);
                let name = PathBuf::from(r).file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_else(|| r.clone());
                let title = Label::new(Some(&if cur.as_deref() == Some(r.as_str()) { format!("✓ {name}") } else { name }));
                title.set_xalign(0.0);
                let sub = Label::new(Some(r));
                sub.set_xalign(0.0);
                sub.add_css_class("ghd-dim");
                sub.add_css_class("ghd-small");
                sub.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
                row.append(&title);
                row.append(&sub);
                list.append(&row);
            }
            let sw = ScrolledWindow::new();
            sw.set_max_content_height(260);
            sw.set_propagate_natural_height(true);
            sw.set_child(Some(&list));
            box_v.append(&sw);

            let repos_rc = Rc::new(repos);
            let s = search.clone();
            let r_c = repos_rc.clone();
            list.set_filter_func(move |row| {
                let q = s.text().to_lowercase();
                q.is_empty() || r_c[row.index() as usize].to_lowercase().contains(&q)
            });
            let l_c = list.clone();
            search.connect_search_changed(move |_| l_c.invalidate_filter());

            let p_c = pop.clone();
            let ui2 = ui_c.clone();
            let r_c2 = repos_rc.clone();
            list.connect_row_activated(move |_, row| {
                p_c.popdown();
                select_repo(&ui2, &r_c2[row.index() as usize]);
            });

            box_v.append(&Separator::new(Orientation::Horizontal));
            let row_btns = GtkBox::new(Orientation::Horizontal, 4);
            row_btns.set_homogeneous(true);
            let b_add = Button::with_label("Add…");
            let b_clone = Button::with_label("Clone…");
            let b_new = Button::with_label("New…");
            let p1 = pop.clone();
            let w1 = ui_c.win.clone();
            b_add.connect_clicked(move |_| {
                p1.popdown();
                let _ = WidgetExt::activate_action(&w1, "win.add-repo", None);
            });
            let p2 = pop.clone();
            let w2 = ui_c.win.clone();
            b_clone.connect_clicked(move |_| {
                p2.popdown();
                let _ = WidgetExt::activate_action(&w2, "win.clone-repo", None);
            });
            let p3 = pop.clone();
            let w3 = ui_c.win.clone();
            b_new.connect_clicked(move |_| {
                p3.popdown();
                let _ = WidgetExt::activate_action(&w3, "win.new-repo", None);
            });
            row_btns.append(&b_add);
            row_btns.append(&b_clone);
            row_btns.append(&b_new);
            box_v.append(&row_btns);

            if let Some(cur_path) = cur {
                let rem = Button::with_label("Remove from list");
                rem.add_css_class("flat");
                rem.add_css_class("destructive-action");
                let p_c = pop.clone();
                let ui2 = ui_c.clone();
                rem.connect_clicked(move |_| {
                    p_c.popdown();
                    ui2.state.borrow_mut().config.remove_repo(&cur_path);
                    attach_watcher(&ui2);
                    refresh_repo(&ui2, true);
                });
                box_v.append(&rem);
            }
            pop.set_child(Some(&box_v));
            pop.popup();
        })
    };
    {
        let op = open_repo_pop.clone();
        repo_btn.connect_clicked(move |_| op());
    }

    // ---- Branch Popover -------------------------------------------------
    let open_branch_pop = {
        let ui_c = ui.clone();
        let bb = branch_btn.clone();
        Rc::new(move || {
            let pop = Popover::new();
            pop.add_css_class("ghd-pop");
            pop.set_parent(&bb);

            let box_v = GtkBox::new(Orientation::Vertical, 4);
            box_v.set_width_request(320);
            box_v.set_margin_top(8);
            box_v.set_margin_bottom(8);
            box_v.set_margin_start(8);
            box_v.set_margin_end(8);

            let top = GtkBox::new(Orientation::Horizontal, 6);
            let search = SearchEntry::new();
            search.set_placeholder_text(Some("Filter branches"));
            search.set_hexpand(true);
            let new_btn = Button::with_label("New…");
            new_btn.add_css_class("ghd-primary");
            let p_c = pop.clone();
            let w_c = ui_c.win.clone();
            new_btn.connect_clicked(move |_| {
                p_c.popdown();
                let _ = WidgetExt::activate_action(&w_c, "win.new-branch", None);
            });
            top.append(&search);
            top.append(&new_btn);
            box_v.append(&top);

            let branches = ui_c.state.borrow().branches.clone();
            let list = ListBox::new();
            list.set_selection_mode(SelectionMode::None);
            list.add_css_class("ghd-pop-list");
            for br in &branches {
                let row = GtkBox::new(Orientation::Horizontal, 6);
                let l = Label::new(Some(&if br.is_current { format!("✓ {}", br.name) } else { br.name.clone() }));
                l.set_xalign(0.0);
                l.set_hexpand(true);
                l.set_ellipsize(gtk4::pango::EllipsizeMode::End);
                row.append(&l);
                if br.is_remote {
                    let tag = Label::new(Some("remote"));
                    tag.add_css_class("ghd-dim");
                    tag.add_css_class("ghd-small");
                    row.append(&tag);
                }
                list.append(&row);
            }
            let sw = ScrolledWindow::new();
            sw.set_max_content_height(280);
            sw.set_propagate_natural_height(true);
            sw.set_child(Some(&list));
            box_v.append(&sw);

            let br_rc = Rc::new(branches);
            let s = search.clone();
            let b_c = br_rc.clone();
            list.set_filter_func(move |row| {
                let q = s.text().to_lowercase();
                q.is_empty() || b_c[row.index() as usize].name.to_lowercase().contains(&q)
            });
            let l_c = list.clone();
            search.connect_search_changed(move |_| l_c.invalidate_filter());

            let p_c = pop.clone();
            let ui2 = ui_c.clone();
            let b_c2 = br_rc.clone();
            list.connect_row_activated(move |_, row| {
                p_c.popdown();
                let br = &b_c2[row.index() as usize];
                let Some(repo) = ui2.state.borrow().config.selected_repo.clone() else { return };
                let (name, is_rem) = (br.name.clone(), br.is_remote);
                let ui3 = ui2.clone();
                spawn_ui(
                    async move { branch::checkout_branch(&PathBuf::from(&repo), &name, is_rem).await },
                    move |res| {
                        if let Err(e) = res {
                            dialogs::show_error(&ui3.win, "Checkout failed", &e.message);
                        }
                        refresh_repo(&ui3, true);
                    },
                );
            });

            // Branch actions (merge, rebase, compare, rename, delete)
            box_v.append(&Separator::new(Orientation::Horizontal));
            let acts = GtkBox::new(Orientation::Horizontal, 4);
            acts.set_homogeneous(true);
            for (lbl, act) in [
                ("Merge…", "win.merge-branch"),
                ("Rebase…", "win.rebase-branch"),
                ("Compare…", "win.compare-branch"),
                ("Rename…", "win.rename-branch"),
                ("Delete…", "win.delete-branch"),
            ] {
                let b = Button::with_label(lbl);
                b.add_css_class("flat");
                b.add_css_class("ghd-linkbtn");
                let p_c = pop.clone();
                let w_c = ui_c.win.clone();
                b.connect_clicked(move |_| {
                    p_c.popdown();
                    let _ = WidgetExt::activate_action(&w_c, act, None);
                });
                acts.append(&b);
            }
            box_v.append(&acts);

            pop.set_child(Some(&box_v));
            pop.popup();
        })
    };
    {
        let ob = open_branch_pop.clone();
        branch_btn.connect_clicked(move |_| ob());
    }

    // ---- Window Actions (menus, context menus, shortcuts) ---------------
    let add_action = |name: &str, f: Box<dyn Fn()>| {
        let act = gio::SimpleAction::new(name, None);
        act.connect_activate(move |_, _| f());
        win.add_action(&act);
    };

    {
        let u = ui.clone();
        add_action("add-repo", Box::new(move || {
            let u2 = u.clone();
            dialogs::pick_folder(&u.win, "Add local repository", move |p| {
                if p.join(".git").exists() {
                    select_repo(&u2, &p.to_string_lossy());
                } else {
                    dialogs::show_error(&u2.win, "Not a Git repository", "Selected folder does not contain .git");
                }
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("clone-repo", Box::new(move || {
            let u2 = u.clone();
            dialogs::show_clone_dialog(&u.win, move |url, dest| {
                let prog = dialogs::ProgressDialog::show(&u2.win, "Cloning repository");
                let (ptx, mut prx) = tokio::sync::mpsc::unbounded_channel::<String>();
                let dest_s = dest.to_string_lossy().to_string();
                let u3 = u2.clone();
                let p2 = Rc::new(prog);
                let p3 = p2.clone();
                glib::MainContext::default().spawn_local(async move {
                    while let Some(l) = prx.recv().await {
                        p3.set_text(&l);
                    }
                });
                spawn_ui(
                    async move { remote::clone_repo(&url, &dest, |l| { let _ = ptx.send(l); }).await },
                    move |res| {
                        p2.close();
                        match res {
                            Ok(()) => select_repo(&u3, &dest_s),
                            Err(e) => dialogs::show_error(&u3.win, "Clone failed", &e.message),
                        }
                    },
                );
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("new-repo", Box::new(move || {
            let u2 = u.clone();
            dialogs::show_create_repo_dialog(&u.win, move |name, path, readme| {
                let p_s = path.to_string_lossy().to_string();
                let u3 = u2.clone();
                spawn_ui(
                    async move { ops::init_repo(&path, if readme { Some(name.as_str()) } else { None }).await },
                    move |res| match res {
                        Ok(()) => select_repo(&u3, &p_s),
                        Err(e) => dialogs::show_error(&u3.win, "Create repository failed", &e.message),
                    },
                );
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("new-branch", Box::new(move || {
            let u2 = u.clone();
            dialogs::text_input(&u.win, "Create a branch", "Branch name", "", "Create branch", move |name| {
                let Some(repo) = u2.state.borrow().config.selected_repo.clone() else { return };
                let u3 = u2.clone();
                spawn_ui(async move { branch::create_branch(&PathBuf::from(&repo), &name).await }, move |res| {
                    if let Err(e) = res {
                        dialogs::show_error(&u3.win, "Create branch failed", &e.message);
                    }
                    refresh_repo(&u3, true);
                });
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("rename-branch", Box::new(move || {
            let cur = u.state.borrow().status.branch.clone().unwrap_or_default();
            if cur.is_empty() { return; }
            let u2 = u.clone();
            let cur_c = cur.clone();
            dialogs::text_input(&u.win, "Rename branch", "New name", &cur, "Rename", move |new_name| {
                let Some(repo) = u2.state.borrow().config.selected_repo.clone() else { return };
                let old = cur_c.clone();
                let u3 = u2.clone();
                spawn_ui(async move { ops::rename_branch(&PathBuf::from(&repo), &old, &new_name).await }, move |res| {
                    if let Err(e) = res {
                        dialogs::show_error(&u3.win, "Rename failed", &e.message);
                    }
                    refresh_repo(&u3, true);
                });
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("delete-branch", Box::new(move || {
            let (cur, list): (String, Vec<String>) = {
                let s = u.state.borrow();
                (
                    s.status.branch.clone().unwrap_or_default(),
                    s.branches.iter().filter(|b| !b.is_remote && !b.is_current).map(|b| b.name.clone()).collect(),
                )
            };
            let _ = cur;
            let u2 = u.clone();
            dialogs::choose_branch(&u.win, "Delete branch", "Choose a local branch to delete:", list, "Delete", move |name| {
                let Some(repo) = u2.state.borrow().config.selected_repo.clone() else { return };
                let u3 = u2.clone();
                spawn_ui(async move { branch::delete_branch(&PathBuf::from(&repo), &name, true).await }, move |res| {
                    if let Err(e) = res {
                        dialogs::show_error(&u3.win, "Delete branch failed", &e.message);
                    }
                    refresh_repo(&u3, true);
                });
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("merge-branch", Box::new(move || {
            let (cur, list) = {
                let s = u.state.borrow();
                (
                    s.status.branch.clone().unwrap_or_else(|| "current".into()),
                    s.branches.iter().filter(|b| !b.is_current).map(|b| b.name.clone()).collect(),
                )
            };
            let u2 = u.clone();
            dialogs::choose_branch(&u.win, "Merge into current branch", &format!("Merge another branch into “{cur}”:"), list, "Merge", move |other| {
                let Some(repo) = u2.state.borrow().config.selected_repo.clone() else { return };
                let u3 = u2.clone();
                spawn_ui(async move { ops::merge(&PathBuf::from(&repo), &other, false).await }, move |res| {
                    if let Err(e) = res {
                        dialogs::show_error(&u3.win, "Merge", &e.message);
                    }
                    refresh_repo(&u3, true);
                });
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("rebase-branch", Box::new(move || {
            let (cur, list) = {
                let s = u.state.borrow();
                (
                    s.status.branch.clone().unwrap_or_else(|| "current".into()),
                    s.branches.iter().filter(|b| !b.is_current).map(|b| b.name.clone()).collect(),
                )
            };
            let u2 = u.clone();
            dialogs::choose_branch(&u.win, "Rebase current branch", &format!("Rebase “{cur}” onto:"), list, "Rebase", move |onto| {
                let Some(repo) = u2.state.borrow().config.selected_repo.clone() else { return };
                let u3 = u2.clone();
                spawn_ui(async move { ops::rebase(&PathBuf::from(&repo), &onto).await }, move |res| {
                    if let Err(e) = res {
                        dialogs::show_error(&u3.win, "Rebase", &e.message);
                    }
                    refresh_repo(&u3, true);
                });
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("compare-branch", Box::new(move || {
            let (cur, list) = {
                let s = u.state.borrow();
                (
                    s.status.branch.clone().unwrap_or_else(|| "HEAD".into()),
                    s.branches.iter().filter(|b| !b.is_current).map(|b| b.name.clone()).collect(),
                )
            };
            let u2 = u.clone();
            dialogs::choose_branch(&u.win, "Compare branches", &format!("Compare “{cur}” with:"), list, "Compare", move |other| {
                let Some(repo) = u2.state.borrow().config.selected_repo.clone() else { return };
                let (u3, cur2, oth2) = (u2.clone(), cur.clone(), other.clone());
                spawn_ui(async move { ops::compare_to(&PathBuf::from(&repo), &other).await }, move |res| match res {
                    Ok((a, b, commits)) => {
                        let u4 = u3.clone();
                        let oth3 = oth2.clone();
                        dialogs::show_compare(&u3.win, &cur2, &oth2, a, b, commits, move || {
                            let Some(repo) = u4.state.borrow().config.selected_repo.clone() else { return };
                            let u5 = u4.clone();
                            spawn_ui(async move { ops::merge(&PathBuf::from(&repo), &oth3, false).await }, move |r| {
                                if let Err(e) = r {
                                    dialogs::show_error(&u5.win, "Merge failed", &e.message);
                                }
                                refresh_repo(&u5, true);
                            });
                        });
                    }
                    Err(e) => dialogs::show_error(&u3.win, "Compare failed", &e.message),
                });
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("stash-all", Box::new(move || {
            let Some(repo) = u.state.borrow().config.selected_repo.clone() else { return };
            let u2 = u.clone();
            spawn_ui(async move { stash::stash_all(&PathBuf::from(&repo)).await }, move |res| {
                if let Err(e) = res {
                    dialogs::show_error(&u2.win, "Stash failed", &e.message);
                } else {
                    u2.footer_lbl.set_text("Stashed all changes");
                }
                refresh_repo(&u2, false);
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("view-stashes", Box::new(move || {
            let Some(repo) = u.state.borrow().config.selected_repo.clone() else { return };
            let (u2, rp) = (u.clone(), PathBuf::from(&repo));
            spawn_ui(async move { stash::list_stashes(&rp).await }, move |res| match res {
                Ok(list) if list.is_empty() => dialogs::show_error(&u2.win, "No stashes", "There are no stashed changes in this repository."),
                Ok(list) => {
                    let u3 = u2.clone();
                    dialogs::show_stashes(&u2.win, PathBuf::from(&repo), list, move || refresh_repo(&u3, false));
                }
                Err(e) => dialogs::show_error(&u2.win, "Stash error", &e.message),
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("discard-all", Box::new(move || {
            let Some(repo) = u.state.borrow().config.selected_repo.clone() else { return };
            let n = u.state.borrow().status.files.len();
            if n == 0 { return; }
            let u2 = u.clone();
            dialogs::confirm_action(
                &u.win,
                "Discard all changes?",
                &format!("This will permanently discard changes in all {n} file(s), including untracked files."),
                "Discard all",
                true,
                move || {
                    spawn_ui(async move { ops::discard_all(&PathBuf::from(&repo)).await }, move |res| {
                        if let Err(e) = res {
                            dialogs::show_error(&u2.win, "Discard all failed", &e.message);
                        }
                        refresh_repo(&u2, false);
                    });
                },
            );
        }));
    }
    {
        let u = ui.clone();
        add_action("force-push", Box::new(move || {
            let u2 = u.clone();
            dialogs::confirm_action(
                &u.win,
                "Force push?",
                "This uses --force-with-lease and may overwrite remote commits on this branch.",
                "Force push",
                true,
                move || run_network(&u2, NetworkAction::Push, true),
            );
        }));
    }
    {
        let u = ui.clone();
        add_action("open-terminal", Box::new(move || {
            if let Some(r) = u.state.borrow().config.selected_repo.clone() {
                system::open_terminal(&PathBuf::from(r));
            }
        }));
    }
    {
        let u = ui.clone();
        add_action("open-editor", Box::new(move || {
            if let Some(r) = u.state.borrow().config.selected_repo.clone() {
                system::open_in_editor(&PathBuf::from(r));
            }
        }));
    }
    {
        let u = ui.clone();
        add_action("open-folder", Box::new(move || {
            if let Some(r) = u.state.borrow().config.selected_repo.clone() {
                system::show_in_file_manager(&PathBuf::from(r));
            }
        }));
    }
    {
        let u = ui.clone();
        add_action("view-github", Box::new(move || {
            let Some(repo) = u.state.borrow().config.selected_repo.clone() else { return };
            let u2 = u.clone();
            spawn_ui(async move { remote::get_remotes(&PathBuf::from(&repo)).await }, move |res| {
                let url = res.ok().and_then(|v| v.into_iter().find_map(|(_, u)| system::github_web_url(&u)));
                match url {
                    Some(u) => { system::open_uri(&u); }
                    None => dialogs::show_error(&u2.win, "Not a GitHub repository", "No GitHub remote URL found."),
                }
            });
        }));
    }
    {
        let u = ui.clone();
        add_action("repo-settings", Box::new(move || {
            let Some(repo) = u.state.borrow().config.selected_repo.clone() else { return };
            let u2 = u.clone();
            dialogs::show_repo_settings(&u.win, PathBuf::from(repo), move || refresh_repo(&u2, false));
        }));
    }
    {
        let u = ui.clone();
        add_action("prefs", Box::new(move || {
            let (theme, gh_user) = {
                let s = u.state.borrow();
                (s.config.theme, s.config.github_user.clone())
            };
            let has_token = gh_user.as_deref().and_then(auth::load_token).is_some();
            let u2 = u.clone();
            dialogs::show_preferences(
                &u.win,
                dialogs::PrefsInit { theme, github_user: gh_user, has_token },
                move |res| {
                    apply_theme(res.theme);
                    let mut s = u2.state.borrow_mut();
                    s.config.theme = res.theme;
                    match res.token {
                        dialogs::TokenChange::Keep => {}
                        dialogs::TokenChange::Set { user, token } => {
                            let _ = auth::save_token(&user, &token);
                            system::install_credentials(&user, &token);
                            s.config.github_user = Some(user);
                        }
                        dialogs::TokenChange::SignOut => {
                            if let Some(ref old) = s.config.github_user {
                                let _ = auth::delete_token(old);
                            }
                            system::clear_credentials();
                            s.config.github_user = None;
                        }
                    }
                    s.config.save();
                },
            );
        }));
    }
    {
        let u = ui.clone();
        add_action("zoom-in", Box::new(move || {
            let mut s = u.state.borrow_mut();
            s.config.zoom = (s.config.zoom + 0.1).min(2.0);
            s.config.save();
            set_zoom(s.config.zoom);
        }));
        let u = ui.clone();
        add_action("zoom-out", Box::new(move || {
            let mut s = u.state.borrow_mut();
            s.config.zoom = (s.config.zoom - 0.1).max(0.7);
            s.config.save();
            set_zoom(s.config.zoom);
        }));
        let u = ui.clone();
        add_action("zoom-reset", Box::new(move || {
            let mut s = u.state.borrow_mut();
            s.config.zoom = 1.0;
            s.config.save();
            set_zoom(1.0);
        }));
    }
    {
        let w = win.clone();
        add_action("shortcuts", Box::new(move || dialogs::show_shortcuts(&w)));
        let w = win.clone();
        add_action("about", Box::new(move || dialogs::show_about(&w)));
    }

    // ---- Context-menu actions (files & commits) -------------------------
    {
        let u = ui.clone();
        add_action("ctx-stage", Box::new(move || {
            if let (Some(r), Some(f)) = (u.state.borrow().config.selected_repo.clone(), u.changes_list.selected_file()) {
                let u2 = u.clone();
                spawn_ui(async move { status::stage_file(&PathBuf::from(&r), &f.path).await }, move |_| refresh_repo(&u2, false));
            }
        }));
        let u = ui.clone();
        add_action("ctx-unstage", Box::new(move || {
            let (repo, hh) = {
                let s = u.state.borrow();
                (s.config.selected_repo.clone(), s.status.head_oid.is_some())
            };
            if let (Some(r), Some(f)) = (repo, u.changes_list.selected_file()) {
                let u2 = u.clone();
                spawn_ui(async move { status::unstage_file(&PathBuf::from(&r), &f.path, hh).await }, move |_| refresh_repo(&u2, false));
            }
        }));
        let u = ui.clone();
        add_action("ctx-discard", Box::new(move || {
            let _ = u.discard_all_btn.emit_clicked();
        }));
        let u = ui.clone();
        add_action("ctx-ignore", Box::new(move || {
            if let (Some(r), Some(f)) = (u.state.borrow().config.selected_repo.clone(), u.changes_list.selected_file()) {
                let u2 = u.clone();
                spawn_ui(async move { ops::add_to_gitignore(&PathBuf::from(&r), &f.path).await }, move |_| refresh_repo(&u2, false));
            }
        }));
        let u = ui.clone();
        add_action("ctx-open-editor", Box::new(move || {
            if let (Some(r), Some(f)) = (u.state.borrow().config.selected_repo.clone(), u.changes_list.selected_file()) {
                system::open_in_editor(&PathBuf::from(r).join(f.path));
            }
        }));
        let u = ui.clone();
        add_action("ctx-show-fm", Box::new(move || {
            if let (Some(r), Some(f)) = (u.state.borrow().config.selected_repo.clone(), u.changes_list.selected_file()) {
                system::show_in_file_manager(&PathBuf::from(r).join(f.path));
            }
        }));
        let u = ui.clone();
        add_action("ctx-copy-path", Box::new(move || {
            if let Some(f) = u.changes_list.selected_file() {
                if let Some(d) = gdk::Display::default() {
                    d.clipboard().set_text(&f.path);
                }
            }
        }));
        let u = ui.clone();
        add_action("ctx-branch-commit", Box::new(move || {
            let Some(c) = u.history_list.selected() else { return };
            let u2 = u.clone();
            dialogs::text_input(&u.win, "Create branch from commit", "Branch name", "", "Create branch", move |name| {
                let Some(r) = u2.state.borrow().config.selected_repo.clone() else { return };
                let oid = c.oid.clone();
                let u3 = u2.clone();
                spawn_ui(async move { ops::create_branch_at(&PathBuf::from(&r), &name, &oid).await }, move |res| {
                    if let Err(e) = res { dialogs::show_error(&u3.win, "Create branch failed", &e.message); }
                    refresh_repo(&u3, true);
                });
            });
        }));
        let u = ui.clone();
        add_action("ctx-cherry-pick", Box::new(move || {
            if let (Some(r), Some(c)) = (u.state.borrow().config.selected_repo.clone(), u.history_list.selected()) {
                let u2 = u.clone();
                spawn_ui(async move { ops::cherry_pick(&PathBuf::from(&r), &c.oid).await }, move |res| {
                    if let Err(e) = res { dialogs::show_error(&u2.win, "Cherry-pick", &e.message); }
                    refresh_repo(&u2, true);
                });
            }
        }));
        let u = ui.clone();
        add_action("ctx-revert-commit", Box::new(move || {
            if let (Some(r), Some(c)) = (u.state.borrow().config.selected_repo.clone(), u.history_list.selected()) {
                let u2 = u.clone();
                spawn_ui(async move { ops::revert_commit(&PathBuf::from(&r), &c.oid).await }, move |res| {
                    if let Err(e) = res { dialogs::show_error(&u2.win, "Revert", &e.message); }
                    refresh_repo(&u2, true);
                });
            }
        }));
        let u = ui.clone();
        add_action("ctx-reset-soft", Box::new(move || {
            if let (Some(r), Some(c)) = (u.state.borrow().config.selected_repo.clone(), u.history_list.selected()) {
                let u2 = u.clone();
                spawn_ui(async move { ops::reset_to(&PathBuf::from(&r), &c.oid, false).await }, move |res| {
                    if let Err(e) = res { dialogs::show_error(&u2.win, "Reset", &e.message); }
                    refresh_repo(&u2, true);
                });
            }
        }));
        let u = ui.clone();
        add_action("ctx-reset-hard", Box::new(move || {
            let (Some(r), Some(c)) = (u.state.borrow().config.selected_repo.clone(), u.history_list.selected()) else { return };
            let u2 = u.clone();
            dialogs::confirm_action(
                &u.win,
                "Hard reset?",
                &format!("Reset current branch to {} and discard all uncommitted changes?", c.short_oid),
                "Hard reset",
                true,
                move || {
                    spawn_ui(async move { ops::reset_to(&PathBuf::from(&r), &c.oid, true).await }, move |res| {
                        if let Err(e) = res { dialogs::show_error(&u2.win, "Reset", &e.message); }
                        refresh_repo(&u2, true);
                    });
                },
            );
        }));
        let u = ui.clone();
        add_action("ctx-copy-sha", Box::new(move || {
            if let Some(c) = u.history_list.selected() {
                if let Some(d) = gdk::Display::default() {
                    d.clipboard().set_text(&c.oid);
                }
            }
        }));
    }

    // ---- Keyboard Shortcuts ---------------------------------------------
    {
        let key = gtk4::EventControllerKey::new();
        let (u, dc, rp, bp) = (ui.clone(), do_commit.clone(), open_repo_pop, open_branch_pop);
        key.connect_key_pressed(move |_, k, _, mods| {
            let ctrl = mods.contains(gdk::ModifierType::CONTROL_MASK);
            let shift = mods.contains(gdk::ModifierType::SHIFT_MASK);
            if k == gdk::Key::F5 {
                refresh_repo(&u, true);
                return glib::Propagation::Stop;
            }
            if !ctrl {
                return glib::Propagation::Proceed;
            }
            match k {
                gdk::Key::Return | gdk::Key::KP_Enter => dc(),
                gdk::Key::_1 => switch_tab(&u, ActiveTab::Changes),
                gdk::Key::_2 => switch_tab(&u, ActiveTab::History),
                gdk::Key::t | gdk::Key::T if !shift => rp(),
                gdk::Key::b | gdk::Key::B => bp(),
                gdk::Key::n | gdk::Key::N if shift => { let _ = WidgetExt::activate_action(&u.win, "win.new-branch", None); }
                gdk::Key::o | gdk::Key::O if shift => { let _ = WidgetExt::activate_action(&u.win, "win.clone-repo", None); }
                gdk::Key::o | gdk::Key::O => { let _ = WidgetExt::activate_action(&u.win, "win.add-repo", None); }
                gdk::Key::p | gdk::Key::P if shift => run_network(&u, NetworkAction::Pull, false),
                gdk::Key::p | gdk::Key::P => run_network(&u, NetworkAction::Push, false),
                gdk::Key::t | gdk::Key::T if shift => run_network(&u, NetworkAction::Fetch, false),
                gdk::Key::grave => { let _ = WidgetExt::activate_action(&u.win, "win.open-terminal", None); }
                gdk::Key::a | gdk::Key::A if shift => { let _ = WidgetExt::activate_action(&u.win, "win.open-editor", None); }
                gdk::Key::f | gdk::Key::F if shift => { let _ = WidgetExt::activate_action(&u.win, "win.open-folder", None); }
                gdk::Key::plus | gdk::Key::equal => { let _ = WidgetExt::activate_action(&u.win, "win.zoom-in", None); }
                gdk::Key::minus => { let _ = WidgetExt::activate_action(&u.win, "win.zoom-out", None); }
                gdk::Key::_0 => { let _ = WidgetExt::activate_action(&u.win, "win.zoom-reset", None); }
                gdk::Key::comma => { let _ = WidgetExt::activate_action(&u.win, "win.prefs", None); }
                gdk::Key::q | gdk::Key::Q => u.win.close(),
                _ => return glib::Propagation::Proceed,
            }
            glib::Propagation::Stop
        });
        win.add_controller(key);
    }

    // Save window size & sidebar width on close
    {
        let st_c = state.clone();
        let p_c = paned.clone();
        win.connect_close_request(move |w| {
            let (width, height) = (w.width(), w.height());
            let mut s = st_c.borrow_mut();
            if width > 300 && height > 200 {
                s.config.window_width = width;
                s.config.window_height = height;
            }
            s.config.sidebar_width = p_c.position().max(220);
            s.config.save();
            glib::Propagation::Proceed
        });
    }

    // Initial load
    if let Ok(test_repo) = std::env::var("GHD_TEST_REPO") {
        select_repo(&ui, &test_repo);
        if std::env::var("GHD_SELFTEST").is_ok() {
            let ui_s = ui.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(1200), move || {
                let st = ui_s.state.borrow();
                println!(
                    "SELFTEST branch={:?} files={} history={} diff_lines={}",
                    st.status.branch,
                    st.status.files.len(),
                    st.history.len(),
                    ui_s.diff_view.line_count()
                );
                if std::env::var("GHD_SELFTEST_QUIT").is_ok() {
                    ui_s.win.close();
                }
            });
        }
    } else {
        attach_watcher(&ui);
        refresh_repo(&ui, true);
    }

    win.present();

    // ---- Developer probe ------------------------------------------------
    if std::env::var("GHD_PROBE").is_ok() {
        let probe = crate::ui::selftest::Probe::start();
        let ui_p = ui.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(2500), move || {
            probe.report("load");
            for i in (0..400).step_by(9) {
                ui_p.changes_list.selection.set_selected(i);
            }
            probe.report("select rows");
            ui_p.select_all_cb.set_active(true);
            let ui_q = ui_p.clone();
            glib::timeout_add_local_once(std::time::Duration::from_millis(4000), move || {
                probe.report("select all + refresh");
                if let Ok(path) = std::env::var("GHD_SCREENSHOT") {
                    crate::ui::selftest::screenshot(&ui_q.win, &path);
                }
                ui_q.win.close();
            });
        });
    } else if let Ok(path) = std::env::var("GHD_SCREENSHOT") {
        let w = win.clone();
        glib::timeout_add_local_once(std::time::Duration::from_millis(2500), move || {
            crate::ui::selftest::screenshot(&w, &path);
            w.close();
        });
    }
}
