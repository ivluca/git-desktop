//! Virtualised lists (GtkListView): only the rows on screen exist as widgets,
//! so thousands of files or commits scroll and refresh without stalling.
use crate::git::{
    log::{CommitEntry, CommitFile},
    status::{ChangeKind, ChangedFile},
};
use gtk4::prelude::*;
use gtk4::{gio, glib, Box as GtkBox, CheckButton, GestureClick, Label, ListItem, ListView, Orientation};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

fn wrap<T: 'static>(v: T) -> glib::BoxedAnyObject {
    glib::BoxedAnyObject::new(v)
}

fn unwrap<T: 'static + Clone>(o: &glib::Object) -> Option<T> {
    o.downcast_ref::<glib::BoxedAnyObject>().map(|b| b.borrow::<T>().clone())
}

fn item_value<T: 'static + Clone>(li: &ListItem) -> Option<T> {
    li.item().and_then(|o| unwrap::<T>(&o))
}

fn kind_class(k: ChangeKind) -> &'static str {
    match k {
        ChangeKind::Modified => "ghd-st-mod",
        ChangeKind::Added => "ghd-st-add",
        ChangeKind::Deleted => "ghd-st-del",
        ChangeKind::Renamed | ChangeKind::Copied => "ghd-st-ren",
        ChangeKind::Untracked => "ghd-st-unt",
        ChangeKind::Conflicted => "ghd-st-conf",
    }
}
const ALL_KIND_CLASSES: [&str; 6] =
    ["ghd-st-mod", "ghd-st-add", "ghd-st-del", "ghd-st-ren", "ghd-st-unt", "ghd-st-conf"];

fn path_markup(path: &str) -> String {
    match path.rsplit_once('/') {
        Some((dir, name)) => format!(
            "<span alpha=\"55%\">{}/</span><b>{}</b>",
            glib::markup_escape_text(dir),
            glib::markup_escape_text(name)
        ),
        None => format!("<b>{}</b>", glib::markup_escape_text(path)),
    }
}

fn badge_label(text: &str) -> Label {
    let l = Label::new(Some(text));
    l.add_css_class("ghd-st");
    l.set_width_chars(2);
    l.set_xalign(0.5);
    l
}

fn child_at<W: IsA<gtk4::Widget>>(row: &GtkBox, n: usize) -> W {
    let mut w = row.first_child();
    for _ in 0..n {
        w = w.and_then(|x| x.next_sibling());
    }
    w.and_downcast::<W>().expect("unexpected row layout")
}

/// A guard shared by a row's setup/bind code so programmatic `set_active`
/// calls are not mistaken for user clicks.
type Guard = Rc<Cell<bool>>;

// ============================================================================
// Changes
// ============================================================================

pub type ToggleCb = Rc<dyn Fn(&ChangedFile, bool)>;
pub type FileContextCb = Rc<dyn Fn(&ChangedFile, &gtk4::Widget, f64, f64)>;

pub struct ChangesList {
    pub view: ListView,
    pub selection: gtk4::SingleSelection,
    store: gio::ListStore,
    files: RefCell<Vec<ChangedFile>>,
    silent: Cell<bool>,
}

impl ChangesList {
    pub fn new(on_toggle: ToggleCb, on_context: FileContextCb) -> Rc<Self> {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk4::SingleSelection::new(Some(store.clone()));
        selection.set_autoselect(false);
        selection.set_can_unselect(true);

        let factory = gtk4::SignalListItemFactory::new();
        factory.connect_setup(move |_, obj| {
            let li = obj.downcast_ref::<ListItem>().unwrap();
            let row = GtkBox::new(Orientation::Horizontal, 9);
            row.add_css_class("ghd-row");

            let cb = CheckButton::new();
            cb.add_css_class("ghd-check");
            cb.set_valign(gtk4::Align::Center);
            let name = Label::new(None);
            name.set_xalign(0.0);
            name.set_hexpand(true);
            name.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
            let badge = badge_label("");
            row.append(&cb);
            row.append(&name);
            row.append(&badge);

            let guard: Guard = Rc::new(Cell::new(false));
            // SAFETY: the key is only ever read back with the same type.
            unsafe { li.set_data("guard", guard.clone()) };

            let li_t = li.clone();
            let g = guard.clone();
            let t = on_toggle.clone();
            cb.connect_toggled(move |c| {
                if g.get() {
                    return;
                }
                if let Some(f) = item_value::<ChangedFile>(&li_t) {
                    t(&f, c.is_active());
                }
            });

            let click = GestureClick::builder().button(3).build();
            let li_c = li.clone();
            let ctx = on_context.clone();
            let row_w: gtk4::Widget = row.clone().upcast();
            click.connect_pressed(move |_, _, x, y| {
                if let Some(f) = item_value::<ChangedFile>(&li_c) {
                    ctx(&f, &row_w, x, y);
                }
            });
            row.add_controller(click);
            li.set_child(Some(&row));
        });
        factory.connect_bind(|_, obj| {
            let li = obj.downcast_ref::<ListItem>().unwrap();
            let Some(f) = item_value::<ChangedFile>(li) else { return };
            let row = li.child().and_downcast::<GtkBox>().unwrap();
            let cb: CheckButton = child_at(&row, 0);
            let name: Label = child_at(&row, 1);
            let badge: Label = child_at(&row, 2);
            // SAFETY: set in `setup` with exactly this type.
            let guard: Guard = unsafe { li.data::<Guard>("guard").unwrap().as_ref().clone() };
            guard.set(true);
            cb.set_inconsistent(false);
            cb.set_active(f.staged && !f.unstaged);
            cb.set_inconsistent(f.staged && f.unstaged);
            guard.set(false);
            name.set_markup(&path_markup(&f.path));
            name.set_tooltip_text(Some(&f.path));
            badge.set_label(f.kind.badge());
            for c in ALL_KIND_CLASSES {
                badge.remove_css_class(c);
            }
            badge.add_css_class(kind_class(f.kind));
        });

        let view = ListView::new(Some(selection.clone()), Some(factory));
        view.add_css_class("ghd-list");
        view.set_vexpand(true);
        Rc::new(Self { view, selection, store, files: RefCell::new(Vec::new()), silent: Cell::new(false) })
    }

    pub fn is_silent(&self) -> bool {
        self.silent.get()
    }

    pub fn len(&self) -> usize {
        self.files.borrow().len()
    }

    pub fn files(&self) -> Vec<ChangedFile> {
        self.files.borrow().clone()
    }

    pub fn selected_file(&self) -> Option<ChangedFile> {
        let pos = self.selection.selected();
        if pos == gtk4::INVALID_LIST_POSITION {
            return None;
        }
        self.files.borrow().get(pos as usize).cloned()
    }

    pub fn select_path(&self, path: &str) -> bool {
        let idx = self.files.borrow().iter().position(|f| f.path == path);
        match idx {
            Some(i) => {
                self.selection.set_selected(i as u32);
                true
            }
            None => false,
        }
    }

    pub fn select_first(&self) {
        if self.len() > 0 {
            self.selection.set_selected(0);
        }
    }

    pub fn select_next(&self, delta: i32) {
        let n = self.len() as i32;
        if n == 0 {
            return;
        }
        let cur = self.selection.selected();
        let cur = if cur == gtk4::INVALID_LIST_POSITION { -1 } else { cur as i32 };
        self.selection.set_selected((cur + delta).clamp(0, n - 1) as u32);
    }

    /// Updates only what changed (prefix/suffix diff) so scrolling and
    /// selection survive refreshes. Returns true if anything changed.
    pub fn set_files(&self, new: &[ChangedFile]) -> bool {
        let old = self.files.borrow().clone();
        if old.as_slice() == new {
            return false;
        }
        let selected_path = self.selected_file().map(|f| f.path);
        self.silent.set(true);

        let (n_old, n_new) = (old.len(), new.len());
        let mut pre = 0;
        while pre < n_old && pre < n_new && old[pre].path == new[pre].path {
            pre += 1;
        }
        let mut suf = 0;
        while suf < n_old - pre && suf < n_new - pre && old[n_old - 1 - suf].path == new[n_new - 1 - suf].path {
            suf += 1;
        }
        let removed = (n_old - pre - suf) as u32;
        let added: Vec<glib::BoxedAnyObject> = new[pre..n_new - suf].iter().map(|f| wrap(f.clone())).collect();
        if removed > 0 || !added.is_empty() {
            self.store.splice(pre as u32, removed, &added);
        }
        // Same path, different state (e.g. staged flag): swap just that row.
        for i in (0..pre).chain(n_new - suf..n_new) {
            let oi = if i < pre { i } else { i + n_old - n_new };
            if old[oi] != new[i] {
                self.store.splice(i as u32, 1, &[wrap(new[i].clone())]);
            }
        }
        *self.files.borrow_mut() = new.to_vec();

        if let Some(p) = selected_path {
            let idx = new.iter().position(|f| f.path == p);
            match idx {
                Some(i) => {
                    if self.selection.selected() != i as u32 {
                        self.selection.set_selected(i as u32);
                    }
                }
                None => self.selection.set_selected(gtk4::INVALID_LIST_POSITION),
            }
        }
        self.silent.set(false);
        true
    }
}

// ============================================================================
// History
// ============================================================================

pub type CommitContextCb = Rc<dyn Fn(&CommitEntry, &gtk4::Widget, f64, f64)>;

pub struct HistoryList {
    pub view: ListView,
    pub selection: gtk4::SingleSelection,
    pub scroller: gtk4::ScrolledWindow,
    store: gio::ListStore,
    commits: RefCell<Vec<CommitEntry>>,
    silent: Cell<bool>,
}

fn avatar_class(email: &str) -> String {
    let h = email.bytes().fold(7u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    format!("ghd-av-{}", h % 8)
}

fn initials(name: &str) -> String {
    let mut it = name.split_whitespace().filter_map(|w| w.chars().next());
    let a = it.next();
    let b = it.next();
    match (a, b) {
        (Some(a), Some(b)) => format!("{a}{b}").to_uppercase(),
        (Some(a), None) => a.to_uppercase().to_string(),
        _ => "?".into(),
    }
}

impl HistoryList {
    pub fn new(on_context: CommitContextCb) -> Rc<Self> {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk4::SingleSelection::new(Some(store.clone()));
        selection.set_autoselect(false);
        selection.set_can_unselect(true);

        let factory = gtk4::SignalListItemFactory::new();
        factory.connect_setup(move |_, obj| {
            let li = obj.downcast_ref::<ListItem>().unwrap();
            let row = GtkBox::new(Orientation::Horizontal, 10);
            row.add_css_class("ghd-row");
            row.add_css_class("ghd-row-hist");
            let av = Label::new(None);
            av.add_css_class("ghd-avatar");
            av.set_valign(gtk4::Align::Center);
            av.set_width_chars(2);

            let text = GtkBox::new(Orientation::Vertical, 1);
            text.set_hexpand(true);
            let summary = Label::new(None);
            summary.set_xalign(0.0);
            summary.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            summary.add_css_class("ghd-title");
            let meta = Label::new(None);
            meta.set_xalign(0.0);
            meta.set_ellipsize(gtk4::pango::EllipsizeMode::End);
            meta.add_css_class("ghd-dim");
            meta.add_css_class("ghd-small");
            text.append(&summary);
            text.append(&meta);
            let sha = Label::new(None);
            sha.add_css_class("ghd-dim");
            sha.add_css_class("ghd-small");
            sha.add_css_class("ghd-mono");
            sha.set_valign(gtk4::Align::Center);
            row.append(&av);
            row.append(&text);
            row.append(&sha);

            let click = GestureClick::builder().button(3).build();
            let li_c = li.clone();
            let ctx = on_context.clone();
            let row_w: gtk4::Widget = row.clone().upcast();
            click.connect_pressed(move |_, _, x, y| {
                if let Some(c) = item_value::<CommitEntry>(&li_c) {
                    ctx(&c, &row_w, x, y);
                }
            });
            row.add_controller(click);
            li.set_child(Some(&row));
        });
        factory.connect_bind(|_, obj| {
            let li = obj.downcast_ref::<ListItem>().unwrap();
            let Some(c) = item_value::<CommitEntry>(li) else { return };
            let row = li.child().and_downcast::<GtkBox>().unwrap();
            let av: Label = child_at(&row, 0);
            let text: GtkBox = child_at(&row, 1);
            let sha: Label = child_at(&row, 2);
            let summary = text.first_child().and_downcast::<Label>().unwrap();
            let meta = summary.next_sibling().and_downcast::<Label>().unwrap();
            av.set_label(&initials(&c.author));
            for i in 0..8 {
                av.remove_css_class(&format!("ghd-av-{i}"));
            }
            av.add_css_class(&avatar_class(&c.email));
            summary.set_label(&c.summary);
            summary.set_tooltip_text(Some(&c.summary));
            meta.set_label(&format!("{} · {}", c.author, c.date_relative));
            sha.set_label(&c.short_oid);
        });

        let view = ListView::new(Some(selection.clone()), Some(factory));
        view.add_css_class("ghd-list");
        let scroller = gtk4::ScrolledWindow::new();
        scroller.set_vexpand(true);
        scroller.set_hscrollbar_policy(gtk4::PolicyType::Never);
        scroller.set_child(Some(&view));
        Rc::new(Self {
            view,
            selection,
            scroller,
            store,
            commits: RefCell::new(Vec::new()),
            silent: Cell::new(false),
        })
    }

    pub fn is_silent(&self) -> bool {
        self.silent.get()
    }

    pub fn len(&self) -> usize {
        self.commits.borrow().len()
    }

    pub fn selected(&self) -> Option<CommitEntry> {
        let pos = self.selection.selected();
        if pos == gtk4::INVALID_LIST_POSITION {
            return None;
        }
        self.commits.borrow().get(pos as usize).cloned()
    }

    pub fn select_first(&self) {
        if self.len() > 0 {
            self.selection.set_selected(0);
        }
    }

    /// Replaces the list, keeping the selected commit and scroll position if it is still present.
    pub fn set_commits(&self, new: Vec<CommitEntry>) {
        let old_oids: Vec<String> = self.commits.borrow().iter().map(|c| c.oid.clone()).collect();
        let new_oids: Vec<String> = new.iter().map(|c| c.oid.clone()).collect();
        if old_oids == new_oids {
            return;
        }
        let sel = self.selected().map(|c| c.oid);
        self.silent.set(true);
        let objs: Vec<glib::BoxedAnyObject> = new.iter().map(|c| wrap(c.clone())).collect();
        let n_old = self.store.n_items();
        // Appending (pagination) keeps the viewport; otherwise replace everything.
        if !old_oids.is_empty() && new_oids.starts_with(&old_oids) {
            self.store.splice(n_old, 0, &objs[old_oids.len()..]);
        } else {
            self.store.splice(0, n_old, &objs);
        }
        *self.commits.borrow_mut() = new;
        if let Some(oid) = sel {
            if let Some(i) = new_oids.iter().position(|o| *o == oid) {
                self.selection.set_selected(i as u32);
            }
        }
        self.silent.set(false);
    }
}

// ============================================================================
// Files of a commit
// ============================================================================

pub struct CommitFilesList {
    pub view: ListView,
    pub selection: gtk4::SingleSelection,
    store: gio::ListStore,
    files: RefCell<Vec<CommitFile>>,
    silent: Cell<bool>,
}

impl CommitFilesList {
    pub fn new() -> Rc<Self> {
        let store = gio::ListStore::new::<glib::BoxedAnyObject>();
        let selection = gtk4::SingleSelection::new(Some(store.clone()));
        selection.set_autoselect(false);
        selection.set_can_unselect(true);
        let factory = gtk4::SignalListItemFactory::new();
        factory.connect_setup(|_, obj| {
            let li = obj.downcast_ref::<ListItem>().unwrap();
            let row = GtkBox::new(Orientation::Horizontal, 8);
            row.add_css_class("ghd-row");
            let badge = badge_label("");
            let name = Label::new(None);
            name.set_xalign(0.0);
            name.set_hexpand(true);
            name.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
            row.append(&badge);
            row.append(&name);
            li.set_child(Some(&row));
        });
        factory.connect_bind(|_, obj| {
            let li = obj.downcast_ref::<ListItem>().unwrap();
            let Some(f) = item_value::<CommitFile>(li) else { return };
            let row = li.child().and_downcast::<GtkBox>().unwrap();
            let badge: Label = child_at(&row, 0);
            let name: Label = child_at(&row, 1);
            let kind = match f.status {
                'A' => ChangeKind::Added,
                'D' => ChangeKind::Deleted,
                'R' | 'C' => ChangeKind::Renamed,
                _ => ChangeKind::Modified,
            };
            badge.set_label(&f.status.to_string());
            for c in ALL_KIND_CLASSES {
                badge.remove_css_class(c);
            }
            badge.add_css_class(kind_class(kind));
            name.set_markup(&path_markup(&f.path));
            name.set_tooltip_text(Some(&f.path));
        });
        let view = ListView::new(Some(selection.clone()), Some(factory));
        view.add_css_class("ghd-list");
        Rc::new(Self { view, selection, store, files: RefCell::new(Vec::new()), silent: Cell::new(false) })
    }

    pub fn is_silent(&self) -> bool {
        self.silent.get()
    }

    pub fn len(&self) -> usize {
        self.files.borrow().len()
    }

    pub fn selected(&self) -> Option<CommitFile> {
        let pos = self.selection.selected();
        if pos == gtk4::INVALID_LIST_POSITION {
            return None;
        }
        self.files.borrow().get(pos as usize).cloned()
    }

    pub fn set_files(&self, files: Vec<CommitFile>) {
        self.silent.set(true);
        let objs: Vec<glib::BoxedAnyObject> = files.iter().map(|f| wrap(f.clone())).collect();
        self.store.splice(0, self.store.n_items(), &objs);
        *self.files.borrow_mut() = files;
        self.silent.set(false);
    }
}
