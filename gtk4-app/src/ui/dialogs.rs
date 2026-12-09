use crate::app::config::ThemePref;
use crate::git::{
    ops, remote,
    stash::{self, StashEntry},
};
use crate::ui::{diff_view::DiffView, spawn_ui};
use gtk4::prelude::*;
use gtk4::{
    Align, Box as GtkBox, Button, FileDialog, Label, ListBox, Orientation, ScrolledWindow, SearchEntry,
    SelectionMode, Spinner, StringList, TextView, Window,
};
use libadwaita as adw;
use libadwaita::prelude::*;
use std::{cell::Cell, path::PathBuf, rc::Rc};

fn window_of(w: &impl IsA<gtk4::Widget>) -> Option<Window> {
    w.root().and_downcast::<Window>()
}

// ---------------------------------------------------------------------------
// Building blocks
// ---------------------------------------------------------------------------

fn make_dialog(title: &str, width: i32) -> (adw::Dialog, GtkBox) {
    let d = adw::Dialog::builder().title(title).content_width(width).build();
    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&adw::HeaderBar::new());
    let body = GtkBox::new(Orientation::Vertical, 14);
    body.set_margin_top(6);
    body.set_margin_bottom(18);
    body.set_margin_start(18);
    body.set_margin_end(18);
    tv.set_content(Some(&body));
    d.set_child(Some(&tv));
    (d, body)
}

fn button_row(dialog: &adw::Dialog, ok_label: &str) -> (GtkBox, Button) {
    let row = GtkBox::new(Orientation::Horizontal, 8);
    row.set_halign(Align::End);
    row.set_margin_top(4);
    let cancel = Button::with_label("Cancel");
    let d = dialog.clone();
    cancel.connect_clicked(move |_| {
        d.close();
    });
    let ok = Button::with_label(ok_label);
    ok.add_css_class("ghd-primary");
    row.append(&cancel);
    row.append(&ok);
    (row, ok)
}

fn entry_row(title: &str, text: &str) -> adw::EntryRow {
    let r = adw::EntryRow::new();
    r.set_title(title);
    r.set_text(text);
    r
}

fn group_with(rows: &[&gtk4::Widget]) -> adw::PreferencesGroup {
    let g = adw::PreferencesGroup::new();
    for r in rows {
        g.add(*r);
    }
    g
}

// ---------------------------------------------------------------------------
// Alerts
// ---------------------------------------------------------------------------

pub fn show_error(parent: &impl IsA<gtk4::Widget>, title: &str, message: &str) {
    let long = message.len() > 140 || message.contains('\n');
    let dlg = adw::AlertDialog::new(Some(title), if long { None } else { Some(message) });
    if long {
        let tv = TextView::new();
        tv.set_editable(false);
        tv.set_monospace(true);
        tv.set_wrap_mode(gtk4::WrapMode::WordChar);
        tv.set_left_margin(8);
        tv.set_right_margin(8);
        tv.set_top_margin(6);
        tv.set_bottom_margin(6);
        tv.buffer().set_text(message);
        let sw = ScrolledWindow::new();
        sw.set_child(Some(&tv));
        sw.set_min_content_height(110);
        sw.set_max_content_height(260);
        sw.set_propagate_natural_height(true);
        sw.add_css_class("card");
        dlg.set_extra_child(Some(&sw));
    }
    dlg.add_response("close", "Close");
    dlg.set_default_response(Some("close"));
    dlg.present(Some(parent));
}

pub fn confirm_action(
    parent: &impl IsA<gtk4::Widget>,
    title: &str,
    detail: &str,
    confirm_label: &str,
    destructive: bool,
    on_confirm: impl FnOnce() + 'static,
) {
    let dlg = adw::AlertDialog::new(Some(title), Some(detail));
    dlg.add_response("cancel", "Cancel");
    dlg.add_response("ok", confirm_label);
    dlg.set_close_response("cancel");
    dlg.set_default_response(Some("cancel"));
    dlg.set_response_appearance(
        "ok",
        if destructive { adw::ResponseAppearance::Destructive } else { adw::ResponseAppearance::Suggested },
    );
    dlg.choose(parent, None::<&gtk4::gio::Cancellable>, move |resp| {
        if resp == "ok" {
            on_confirm();
        }
    });
}

pub fn pick_folder(parent: &impl IsA<gtk4::Widget>, title: &str, on_pick: impl FnOnce(PathBuf) + 'static) {
    let fd = FileDialog::builder().title(title).modal(true).build();
    let win = window_of(parent);
    fd.select_folder(win.as_ref(), None::<&gtk4::gio::Cancellable>, move |res| {
        if let Ok(file) = res {
            if let Some(p) = file.path() {
                on_pick(p);
            }
        }
    });
}

// ---------------------------------------------------------------------------
// Small forms
// ---------------------------------------------------------------------------

pub fn text_input(
    parent: &impl IsA<gtk4::Widget>,
    title: &str,
    label: &str,
    initial: &str,
    ok_label: &str,
    on_ok: impl Fn(String) + 'static,
) {
    let (dlg, body) = make_dialog(title, 400);
    let row = entry_row(label, initial);
    body.append(&group_with(&[row.upcast_ref()]));
    let (btns, ok) = button_row(&dlg, ok_label);
    ok.set_sensitive(!initial.trim().is_empty());
    body.append(&btns);

    let ok_c = ok.clone();
    row.connect_changed(move |r| ok_c.set_sensitive(!r.text().trim().is_empty()));

    let on_ok = Rc::new(on_ok);
    let submit = {
        let (d, r) = (dlg.clone(), row.clone());
        Rc::new(move || {
            let v = r.text().trim().to_string();
            if !v.is_empty() {
                on_ok(v);
                d.close();
            }
        })
    };
    let s1 = submit.clone();
    ok.connect_clicked(move |_| s1());
    row.connect_entry_activated(move |_| submit());
    dlg.set_focus(Some(&row));
    dlg.present(Some(parent));
}

pub fn choose_branch(
    parent: &impl IsA<gtk4::Widget>,
    title: &str,
    description: &str,
    branches: Vec<String>,
    ok_label: &str,
    on_ok: impl Fn(String) + 'static,
) {
    let (dlg, body) = make_dialog(title, 420);
    let desc = Label::new(Some(description));
    desc.set_wrap(true);
    desc.set_xalign(0.0);
    desc.add_css_class("ghd-dim");
    body.append(&desc);

    let search = SearchEntry::new();
    search.set_placeholder_text(Some("Filter branches"));
    body.append(&search);

    let list = ListBox::new();
    list.set_selection_mode(SelectionMode::Single);
    list.add_css_class("boxed-list");
    for b in &branches {
        let row = adw::ActionRow::new();
        row.set_title(&gtk4::glib::markup_escape_text(b));
        list.append(&row);
    }
    let sw = ScrolledWindow::new();
    sw.set_min_content_height(220);
    sw.set_max_content_height(300);
    sw.set_child(Some(&list));
    body.append(&sw);

    let names = Rc::new(branches);
    let (btns, ok) = button_row(&dlg, ok_label);
    ok.set_sensitive(false);
    body.append(&btns);

    let s = search.clone();
    let n = names.clone();
    list.set_filter_func(move |row| {
        let q = s.text().to_lowercase();
        q.is_empty() || n[row.index() as usize].to_lowercase().contains(&q)
    });
    let l = list.clone();
    search.connect_search_changed(move |_| l.invalidate_filter());
    let ok_c = ok.clone();
    list.connect_row_selected(move |_, r| ok_c.set_sensitive(r.is_some()));

    let on_ok = Rc::new(on_ok);
    let pick = {
        let (d, l, n) = (dlg.clone(), list.clone(), names.clone());
        Rc::new(move || {
            if let Some(r) = l.selected_row() {
                on_ok(n[r.index() as usize].clone());
                d.close();
            }
        })
    };
    let p1 = pick.clone();
    ok.connect_clicked(move |_| p1());
    list.connect_row_activated(move |_, _| pick());
    dlg.present(Some(parent));
}

// ---------------------------------------------------------------------------
// Clone / Create repository
// ---------------------------------------------------------------------------

fn folder_suffix(row: &adw::EntryRow, parent_dialog: &adw::Dialog) {
    let b = Button::from_icon_name("folder-open-symbolic");
    b.add_css_class("flat");
    b.set_valign(Align::Center);
    b.set_tooltip_text(Some("Choose a folder…"));
    let r = row.clone();
    let d = parent_dialog.clone();
    b.connect_clicked(move |_| {
        let r2 = r.clone();
        pick_folder(&d, "Choose a folder", move |p| r2.set_text(&p.to_string_lossy()));
    });
    row.add_suffix(&b);
}

pub fn show_clone_dialog(parent: &impl IsA<gtk4::Widget>, on_clone: impl Fn(String, PathBuf) + 'static) {
    let (dlg, body) = make_dialog("Clone a repository", 480);
    let url = entry_row("Repository URL (HTTPS or SSH)", "");
    let default_dir = dirs::home_dir().unwrap_or_default().join("Programs");
    let dest = entry_row("Local folder", &default_dir.to_string_lossy());
    folder_suffix(&dest, &dlg);
    body.append(&group_with(&[url.upcast_ref(), dest.upcast_ref()]));
    let hint = Label::new(Some("Example: https://github.com/owner/repo.git or git@github.com:owner/repo.git"));
    hint.add_css_class("ghd-dim");
    hint.add_css_class("ghd-small");
    hint.set_xalign(0.0);
    hint.set_wrap(true);
    body.append(&hint);

    let (btns, ok) = button_row(&dlg, "Clone");
    ok.set_sensitive(false);
    body.append(&btns);
    let ok_c = ok.clone();
    url.connect_changed(move |r| ok_c.set_sensitive(!r.text().trim().is_empty()));

    let on_clone = Rc::new(on_clone);
    let submit = {
        let (d, u, de) = (dlg.clone(), url.clone(), dest.clone());
        Rc::new(move || {
            let url = u.text().trim().to_string();
            if url.is_empty() {
                return;
            }
            let base = PathBuf::from(de.text().trim());
            let name = url.trim_end_matches('/').trim_end_matches(".git").rsplit(['/', ':']).next().unwrap_or("repo").to_string();
            let dest = if base.ends_with(&name) { base } else { base.join(&name) };
            on_clone(url, dest);
            d.close();
        })
    };
    let s1 = submit.clone();
    ok.connect_clicked(move |_| s1());
    url.connect_entry_activated(move |_| submit());
    dlg.set_focus(Some(&url));
    dlg.present(Some(parent));
}

pub fn show_create_repo_dialog(parent: &impl IsA<gtk4::Widget>, on_create: impl Fn(String, PathBuf, bool) + 'static) {
    let (dlg, body) = make_dialog("Create a new repository", 480);
    let name = entry_row("Name", "");
    let default_dir = dirs::home_dir().unwrap_or_default().join("Programs");
    let path = entry_row("Local folder", &default_dir.to_string_lossy());
    folder_suffix(&path, &dlg);
    let readme = adw::SwitchRow::new();
    readme.set_title("Initialize with a README");
    readme.set_active(true);
    body.append(&group_with(&[name.upcast_ref(), path.upcast_ref(), readme.upcast_ref()]));
    let (btns, ok) = button_row(&dlg, "Create repository");
    ok.set_sensitive(false);
    body.append(&btns);
    let ok_c = ok.clone();
    name.connect_changed(move |r| ok_c.set_sensitive(!r.text().trim().is_empty()));

    let (d, n, p, r) = (dlg.clone(), name.clone(), path.clone(), readme.clone());
    ok.connect_clicked(move |_| {
        let nm = n.text().trim().to_string();
        if !nm.is_empty() {
            on_create(nm.clone(), PathBuf::from(p.text().trim()).join(&nm), r.is_active());
            d.close();
        }
    });
    dlg.set_focus(Some(&name));
    dlg.present(Some(parent));
}

// ---------------------------------------------------------------------------
// Progress
// ---------------------------------------------------------------------------

pub struct ProgressDialog {
    dialog: adw::Dialog,
    label: Label,
}

impl ProgressDialog {
    pub fn show(parent: &impl IsA<gtk4::Widget>, title: &str) -> Self {
        let dialog = adw::Dialog::builder().title(title).content_width(420).can_close(false).build();
        let body = GtkBox::new(Orientation::Vertical, 14);
        body.set_margin_top(24);
        body.set_margin_bottom(24);
        body.set_margin_start(24);
        body.set_margin_end(24);
        let spinner = Spinner::new();
        spinner.set_size_request(32, 32);
        spinner.start();
        let label = Label::new(Some("Starting…"));
        label.set_wrap(true);
        label.add_css_class("ghd-dim");
        label.set_ellipsize(gtk4::pango::EllipsizeMode::End);
        body.append(&spinner);
        body.append(&label);
        dialog.set_child(Some(&body));
        dialog.present(Some(parent));
        Self { dialog, label }
    }

    pub fn set_text(&self, t: &str) {
        self.label.set_text(t);
    }

    pub fn close(&self) {
        self.dialog.set_can_close(true);
        self.dialog.force_close();
    }
}

// ---------------------------------------------------------------------------
// Preferences
// ---------------------------------------------------------------------------

pub struct PrefsInit {
    pub theme: ThemePref,
    pub github_user: Option<String>,
    pub has_token: bool,
}

pub enum TokenChange {
    Keep,
    Set { user: String, token: String },
    SignOut,
}

pub struct PrefsResult {
    pub theme: ThemePref,
    pub token: TokenChange,
}

pub fn show_preferences(parent: &impl IsA<gtk4::Widget>, init: PrefsInit, on_save: impl Fn(PrefsResult) + 'static) {
    let (dlg, body) = make_dialog("Preferences", 500);
    dlg.set_follows_content_size(true);

    let ident = adw::PreferencesGroup::new();
    ident.set_title("Git identity");
    ident.set_description(Some("Used for commits you make. Stored in your global Git config."));
    let name = entry_row("user.name", "");
    let email = entry_row("user.email", "");
    ident.add(&name);
    ident.add(&email);
    body.append(&ident);

    let gh = adw::PreferencesGroup::new();
    gh.set_title("GitHub account");
    gh.set_description(Some("Used for HTTPS push/pull. SSH remotes keep using your SSH keys."));
    let user = entry_row("Username", init.github_user.as_deref().unwrap_or(""));
    let token = adw::PasswordEntryRow::new();
    token.set_title(if init.has_token { "Personal access token (saved — leave empty to keep)" } else { "Personal access token" });
    gh.add(&user);
    gh.add(&token);
    let gh_actions = GtkBox::new(Orientation::Horizontal, 8);
    gh_actions.set_margin_top(6);
    let import = Button::with_label("Import from GitHub CLI");
    let signout = Button::with_label("Sign out");
    signout.add_css_class("destructive-action");
    signout.set_sensitive(init.has_token);
    gh_actions.append(&import);
    gh_actions.append(&signout);
    let gh_box = GtkBox::new(Orientation::Vertical, 0);
    gh_box.append(&gh);
    gh_box.append(&gh_actions);
    body.append(&gh_box);

    let ap = adw::PreferencesGroup::new();
    ap.set_title("Appearance");
    let theme = adw::ComboRow::new();
    theme.set_title("Theme");
    theme.set_model(Some(&StringList::new(&["Follow system", "Light", "Dark"])));
    theme.set_selected(match init.theme {
        ThemePref::System => 0,
        ThemePref::Light => 1,
        ThemePref::Dark => 2,
    });
    ap.add(&theme);
    body.append(&ap);

    let (btns, ok) = button_row(&dlg, "Save");
    body.append(&btns);

    // Prefill git identity.
    let (n2, e2) = (name.clone(), email.clone());
    spawn_ui(
        async {
            (
                remote::get_config_value(None, "user.name").await.unwrap_or_default(),
                remote::get_config_value(None, "user.email").await.unwrap_or_default(),
            )
        },
        move |(n, e)| {
            n2.set_text(&n);
            e2.set_text(&e);
        },
    );

    // Import credentials from `gh`.
    let (u2, t2, d2) = (user.clone(), token.clone(), dlg.clone());
    import.connect_clicked(move |b| {
        b.set_sensitive(false);
        let (u3, t3, d3, b3) = (u2.clone(), t2.clone(), d2.clone(), b.clone());
        spawn_ui(crate::app::system::import_from_gh(), move |res| {
            b3.set_sensitive(true);
            match res {
                Ok((login, tok)) => {
                    u3.set_text(&login);
                    t3.set_text(&tok);
                }
                Err(e) => show_error(&d3, "GitHub CLI", &e),
            }
        });
    });

    let signed_out = Rc::new(Cell::new(false));
    let (so, u4, t4) = (signed_out.clone(), user.clone(), token.clone());
    signout.connect_clicked(move |b| {
        so.set(true);
        u4.set_text("");
        t4.set_text("");
        b.set_sensitive(false);
    });

    let (d5, n5, e5, u5, t5, th5) = (dlg.clone(), name.clone(), email.clone(), user.clone(), token.clone(), theme.clone());
    ok.connect_clicked(move |_| {
        let (nm, em) = (n5.text().trim().to_string(), e5.text().trim().to_string());
        spawn_ui(
            async move {
                if !nm.is_empty() {
                    let _ = remote::set_global_config("user.name", &nm).await;
                }
                if !em.is_empty() {
                    let _ = remote::set_global_config("user.email", &em).await;
                }
            },
            |_| {},
        );
        let tok = t5.text().trim().to_string();
        let usr = u5.text().trim().to_string();
        let change = if signed_out.get() {
            TokenChange::SignOut
        } else if !tok.is_empty() && !usr.is_empty() {
            TokenChange::Set { user: usr, token: tok }
        } else {
            TokenChange::Keep
        };
        on_save(PrefsResult {
            theme: match th5.selected() {
                1 => ThemePref::Light,
                2 => ThemePref::Dark,
                _ => ThemePref::System,
            },
            token: change,
        });
        d5.close();
    });
    dlg.present(Some(parent));
}

// ---------------------------------------------------------------------------
// Repository settings
// ---------------------------------------------------------------------------

pub fn show_repo_settings(parent: &impl IsA<gtk4::Widget>, repo: PathBuf, on_saved: impl Fn() + 'static) {
    let (dlg, body) = make_dialog("Repository settings", 520);
    let remote_row = entry_row("Remote “origin” URL", "");
    let uname = entry_row("user.name (this repository only)", "");
    let uemail = entry_row("user.email (this repository only)", "");
    body.append(&group_with(&[remote_row.upcast_ref(), uname.upcast_ref(), uemail.upcast_ref()]));

    let ig_label = Label::new(Some("Ignored files (.gitignore)"));
    ig_label.set_xalign(0.0);
    ig_label.add_css_class("heading");
    body.append(&ig_label);
    let ig = TextView::new();
    ig.set_monospace(true);
    ig.set_left_margin(8);
    ig.set_top_margin(6);
    let sw = ScrolledWindow::new();
    sw.set_min_content_height(150);
    sw.set_max_content_height(220);
    sw.add_css_class("card");
    sw.set_child(Some(&ig));
    body.append(&sw);
    let (btns, ok) = button_row(&dlg, "Save");
    body.append(&btns);

    let (r2, un2, ue2, ig2, repo2) = (remote_row.clone(), uname.clone(), uemail.clone(), ig.clone(), repo.clone());
    spawn_ui(
        async move {
            let url = remote::get_remotes(&repo2).await.ok().and_then(|v| v.into_iter().find(|(n, _)| n == "origin").map(|(_, u)| u)).unwrap_or_default();
            let n = remote::get_config_value(Some(&repo2), "user.name").await.unwrap_or_default();
            let e = remote::get_config_value(Some(&repo2), "user.email").await.unwrap_or_default();
            let gi = tokio::fs::read_to_string(repo2.join(".gitignore")).await.unwrap_or_default();
            (url, n, e, gi)
        },
        move |(url, n, e, gi)| {
            r2.set_text(&url);
            un2.set_text(&n);
            ue2.set_text(&e);
            ig2.buffer().set_text(&gi);
        },
    );

    let d = dlg.clone();
    ok.connect_clicked(move |_| {
        let url = remote_row.text().trim().to_string();
        let (n, e) = (uname.text().trim().to_string(), uemail.text().trim().to_string());
        let buf = ig.buffer();
        let gi = buf.text(&buf.start_iter(), &buf.end_iter(), false).to_string();
        let repo = repo.clone();
        spawn_ui(
            async move {
                if !url.is_empty() {
                    let _ = ops::set_remote_url(&repo, "origin", &url).await;
                }
                for (k, v) in [("user.name", n), ("user.email", e)] {
                    if !v.is_empty() {
                        let _ = crate::git::runner::run_git(&repo, &["config", k, &v]).await;
                    }
                }
                let _ = tokio::fs::write(repo.join(".gitignore"), gi).await;
            },
            |_| {},
        );
        on_saved();
        d.close();
    });
    dlg.present(Some(parent));
}

// ---------------------------------------------------------------------------
// Stashes
// ---------------------------------------------------------------------------

pub fn show_stashes(parent: &impl IsA<gtk4::Widget>, repo: PathBuf, stashes: Vec<StashEntry>, on_changed: impl Fn() + 'static) {
    let dlg = adw::Dialog::builder().title("Stashed changes").content_width(900).content_height(560).build();
    let tv = adw::ToolbarView::new();
    tv.add_top_bar(&adw::HeaderBar::new());

    let root = GtkBox::new(Orientation::Horizontal, 0);
    let left = GtkBox::new(Orientation::Vertical, 8);
    left.set_size_request(280, -1);
    left.set_margin_top(8);
    left.set_margin_bottom(12);
    left.set_margin_start(12);
    left.set_margin_end(12);
    let list = ListBox::new();
    list.set_selection_mode(SelectionMode::Single);
    list.add_css_class("boxed-list");
    for s in &stashes {
        let row = adw::ActionRow::new();
        row.set_title(&gtk4::glib::markup_escape_text(&s.message));
        row.set_subtitle(&format!("stash@{{{}}}", s.index));
        list.append(&row);
    }
    let sw = ScrolledWindow::new();
    sw.set_vexpand(true);
    sw.set_child(Some(&list));
    left.append(&sw);

    let restore = Button::with_label("Restore (pop)");
    restore.add_css_class("ghd-primary");
    let apply = Button::with_label("Apply, keep stash");
    let discard = Button::with_label("Discard stash");
    discard.add_css_class("destructive-action");
    for b in [&restore, &apply, &discard] {
        b.set_sensitive(false);
        left.append(b);
    }

    let diff = DiffView::new(Rc::new(|_, _| {}), Rc::new(|_| {}));
    diff.show_empty("view-list-symbolic", "Select a stash", "Choose a stash on the left to preview it.");
    root.append(&left);
    root.append(&diff.root);
    tv.set_content(Some(&root));
    dlg.set_child(Some(&tv));

    let stashes = Rc::new(stashes);
    {
        let (st, rp, d) = (stashes.clone(), repo.clone(), diff.clone());
        let (b1, b2, b3) = (restore.clone(), apply.clone(), discard.clone());
        list.connect_row_selected(move |_, row| {
            for b in [&b1, &b2, &b3] {
                b.set_sensitive(row.is_some());
            }
            let Some(row) = row else { return };
            let idx = st[row.index() as usize].index;
            let (rp2, d2) = (rp.clone(), d.clone());
            spawn_ui(async move { stash::stash_diff(&rp2, idx).await }, move |res| match res {
                Ok(df) => d2.show_diff(&format!("stash@{{{idx}}}"), &format!("stash@{{{idx}}}"), Rc::new(df)),
                Err(e) => d2.show_empty("dialog-error-symbolic", "Could not load the stash", &e.message),
            });
        });
    }

    let on_changed = Rc::new(on_changed);
    let wire = |btn: &Button, kind: u8| {
        let (l, st, rp, d, oc) = (list.clone(), stashes.clone(), repo.clone(), dlg.clone(), on_changed.clone());
        btn.connect_clicked(move |_| {
            let Some(row) = l.selected_row() else { return };
            let idx = st[row.index() as usize].index;
            let (rp2, d2, oc2) = (rp.clone(), d.clone(), oc.clone());
            spawn_ui(
                async move {
                    match kind {
                        0 => stash::apply(&rp2, idx, true).await,
                        1 => stash::apply(&rp2, idx, false).await,
                        _ => stash::drop(&rp2, idx).await,
                    }
                },
                move |res| match res {
                    Ok(()) => {
                        oc2();
                        d2.close();
                    }
                    Err(e) => show_error(&d2, "Stash operation failed", &e.message),
                },
            );
        });
    };
    wire(&restore, 0);
    wire(&apply, 1);
    wire(&discard, 2);
    if !stashes.is_empty() {
        if let Some(r) = list.row_at_index(0) {
            list.select_row(Some(&r));
        }
    }
    dlg.present(Some(parent));
}

// ---------------------------------------------------------------------------
// Compare / About / Shortcuts
// ---------------------------------------------------------------------------

pub fn show_compare(
    parent: &impl IsA<gtk4::Widget>,
    current: &str,
    other: &str,
    ahead: u32,
    behind: u32,
    commits: Vec<String>,
    on_merge: impl FnOnce() + 'static,
) {
    let heading = format!("{current} vs {other}");
    let mut body = format!("“{current}” is {ahead} commit(s) ahead and {behind} commit(s) behind “{other}”.");
    if !commits.is_empty() {
        body.push_str(&format!("\n\nCommits in “{other}” that are not in “{current}”:\n"));
        for c in commits.iter().take(30) {
            body.push_str(&format!("\n• {c}"));
        }
        if commits.len() > 30 {
            body.push_str(&format!("\n… and {} more", commits.len() - 30));
        }
    }
    let dlg = adw::AlertDialog::new(Some(&heading), Some(&body));
    dlg.add_response("close", "Close");
    if behind > 0 {
        dlg.add_response("merge", &format!("Merge {other} into {current}"));
        dlg.set_response_appearance("merge", adw::ResponseAppearance::Suggested);
    }
    dlg.set_close_response("close");
    dlg.choose(parent, None::<&gtk4::gio::Cancellable>, move |r| {
        if r == "merge" {
            on_merge();
        }
    });
}

pub fn show_about(parent: &impl IsA<gtk4::Widget>) {
    let d = adw::AboutDialog::builder()
        .application_name("GitHub Desktop Lite")
        .application_icon("github-desktop-lite")
        .developer_name("GitHub Desktop Lite contributors")
        .version(env!("CARGO_PKG_VERSION"))
        .comments("A fast, native GTK4 Git client for Linux, inspired by GitHub Desktop.")
        .website("https://github.com/shiftkey/desktop")
        .license_type(gtk4::License::MitX11)
        .build();
    d.present(Some(parent));
}

pub const SHORTCUTS: &[(&str, &str)] = &[
    ("Refresh", "F5"),
    ("Commit", "Ctrl+Enter"),
    ("Show Changes", "Ctrl+1"),
    ("Show History", "Ctrl+2"),
    ("Switch repository", "Ctrl+T"),
    ("Switch branch", "Ctrl+B"),
    ("New branch", "Ctrl+Shift+N"),
    ("Add local repository", "Ctrl+O"),
    ("Clone repository", "Ctrl+Shift+O"),
    ("Push", "Ctrl+P"),
    ("Pull", "Ctrl+Shift+P"),
    ("Fetch", "Ctrl+Shift+T"),
    ("Open in terminal", "Ctrl+`"),
    ("Open in editor", "Ctrl+Shift+A"),
    ("Show in file manager", "Ctrl+Shift+F"),
    ("Zoom in / out / reset", "Ctrl++ / Ctrl+- / Ctrl+0"),
    ("Next / previous file", "↓ / ↑"),
    ("Preferences", "Ctrl+,"),
    ("Quit", "Ctrl+Q"),
];

pub fn show_shortcuts(parent: &impl IsA<gtk4::Widget>) {
    let (dlg, body) = make_dialog("Keyboard shortcuts", 460);
    let g = adw::PreferencesGroup::new();
    for (name, keys) in SHORTCUTS {
        let row = adw::ActionRow::new();
        row.set_title(name);
        let k = Label::new(Some(keys));
        k.add_css_class("ghd-dim");
        k.add_css_class("ghd-mono");
        row.add_suffix(&k);
        g.add(&row);
    }
    let sw = ScrolledWindow::new();
    sw.set_min_content_height(420);
    sw.set_child(Some(&g));
    body.append(&sw);
    dlg.present(Some(parent));
}
