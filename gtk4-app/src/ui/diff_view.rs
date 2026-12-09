use crate::git::diff::{DiffLineKind, DiffSource, FileDiff};
use crate::git::patch::HunkAction;
use gtk4::prelude::*;
use gtk4::{
    glib, Box as GtkBox, Button, Label, Orientation, ScrolledWindow, Stack, TextBuffer, TextTag, TextView,
    ToggleButton,
};
use libadwaita as adw;
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};

/// Lines rendered per idle iteration, so even huge diffs never block the UI.
const CHUNK: usize = 1200;
/// Hard cap on rendered lines (the rest is reported in a notice).
const MAX_RENDER_LINES: usize = 20_000;

pub struct DiffView {
    pub root: GtkBox,
    stack: Stack,
    status: adw::StatusPage,
    title: Label,
    add_cnt: Label,
    del_cnt: Label,
    notice: Label,
    ws_toggle: ToggleButton,
    ws_silent: Cell<bool>,
    view: TextView,
    buffer: TextBuffer,
    scroll: ScrolledWindow,
    tag_add: TextTag,
    tag_del: TextTag,
    tag_hunk: TextTag,
    tag_gutter: TextTag,
    generation: Cell<u64>,
    current_key: RefCell<String>,
    on_hunk: Rc<dyn Fn(usize, HunkAction)>,
}

impl DiffView {
    pub fn new(on_hunk: Rc<dyn Fn(usize, HunkAction)>, on_ws: Rc<dyn Fn(bool)>) -> Rc<Self> {
        let root = GtkBox::new(Orientation::Vertical, 0);
        root.set_hexpand(true);
        root.set_vexpand(true);

        // ---- header strip --------------------------------------------------
        let header = GtkBox::new(Orientation::Horizontal, 10);
        header.add_css_class("ghd-diff-header");
        let title = Label::new(None);
        title.set_xalign(0.0);
        title.set_hexpand(true);
        title.set_ellipsize(gtk4::pango::EllipsizeMode::Start);
        title.add_css_class("ghd-diff-title");
        let add_cnt = Label::new(None);
        add_cnt.add_css_class("ghd-cnt-add");
        let del_cnt = Label::new(None);
        del_cnt.add_css_class("ghd-cnt-del");
        let ws_toggle = ToggleButton::with_label("Hide whitespace");
        ws_toggle.add_css_class("flat");
        ws_toggle.add_css_class("ghd-linkbtn");
        ws_toggle.set_tooltip_text(Some("Ignore whitespace-only changes"));
        header.append(&title);
        header.append(&add_cnt);
        header.append(&del_cnt);
        header.append(&ws_toggle);
        root.append(&header);

        let notice = Label::new(None);
        notice.set_xalign(0.0);
        notice.add_css_class("ghd-notice");
        notice.set_visible(false);
        root.append(&notice);

        // ---- text area -----------------------------------------------------
        let buffer = TextBuffer::new(None);
        let table = buffer.tag_table();
        let tag_add = TextTag::new(Some("add"));
        let tag_del = TextTag::new(Some("del"));
        let tag_hunk = TextTag::new(Some("hunk"));
        let tag_gutter = TextTag::new(Some("gutter"));
        for t in [&tag_add, &tag_del, &tag_hunk, &tag_gutter] {
            table.add(t);
        }

        let view = TextView::with_buffer(&buffer);
        view.set_editable(false);
        view.set_cursor_visible(false);
        view.set_monospace(true);
        view.set_left_margin(4);
        view.set_right_margin(12);
        view.set_top_margin(2);
        view.set_bottom_margin(8);
        view.set_pixels_above_lines(1);
        view.set_pixels_below_lines(1);
        view.add_css_class("ghd-diff-text");

        let scroll = ScrolledWindow::new();
        scroll.set_hexpand(true);
        scroll.set_vexpand(true);
        scroll.set_child(Some(&view));

        let status = adw::StatusPage::new();
        status.set_vexpand(true);
        status.add_css_class("compact");

        let stack = Stack::new();
        stack.set_vexpand(true);
        stack.add_named(&status, Some("empty"));
        stack.add_named(&scroll, Some("diff"));
        stack.set_visible_child_name("empty");
        root.append(&stack);

        let dv = Rc::new(Self {
            root,
            stack,
            status,
            title,
            add_cnt,
            del_cnt,
            notice,
            ws_toggle: ws_toggle.clone(),
            ws_silent: Cell::new(false),
            view,
            buffer,
            scroll,
            tag_add,
            tag_del,
            tag_hunk,
            tag_gutter,
            generation: Cell::new(0),
            current_key: RefCell::new(String::new()),
            on_hunk,
        });

        let dv_ws = dv.clone();
        ws_toggle.connect_toggled(move |t| {
            if !dv_ws.ws_silent.get() {
                on_ws(t.is_active());
            }
        });

        dv.refresh_colors();
        let weak = Rc::downgrade(&dv);
        adw::StyleManager::default().connect_dark_notify(move |_| {
            if let Some(d) = weak.upgrade() {
                d.refresh_colors();
            }
        });
        dv.show_empty("document-edit-symbolic", "No file selected", "Select a file to see its changes.");
        dv
    }

    pub fn set_whitespace_toggle(&self, active: bool) {
        self.ws_silent.set(true);
        self.ws_toggle.set_active(active);
        self.ws_silent.set(false);
    }

    pub fn refresh_colors(&self) {
        let dark = adw::StyleManager::default().is_dark();
        if dark {
            self.tag_add.set_paragraph_background(Some("#12261a"));
            self.tag_del.set_paragraph_background(Some("#2d1519"));
            self.tag_hunk.set_paragraph_background(Some("#16233a"));
            self.tag_hunk.set_foreground(Some("#7cb7ff"));
            self.tag_gutter.set_foreground(Some("#6e7681"));
        } else {
            self.tag_add.set_paragraph_background(Some("#dafbe1"));
            self.tag_del.set_paragraph_background(Some("#ffebe9"));
            self.tag_hunk.set_paragraph_background(Some("#ddf4ff"));
            self.tag_hunk.set_foreground(Some("#0550ae"));
            self.tag_gutter.set_foreground(Some("#8c959f"));
        }
    }

    pub fn show_empty(&self, icon: &str, title: &str, description: &str) {
        self.generation.set(self.generation.get() + 1);
        self.status.set_icon_name(Some(icon));
        self.status.set_title(title);
        self.status.set_description(Some(description));
        self.title.set_text("");
        self.add_cnt.set_text("");
        self.del_cnt.set_text("");
        self.notice.set_visible(false);
        self.current_key.borrow_mut().clear();
        self.stack.set_visible_child_name("empty");
    }

    pub fn text_len(&self) -> i32 {
        self.buffer.char_count()
    }

    pub fn line_count(&self) -> i32 {
        self.buffer.line_count()
    }

    /// Displays `diff`. `key` identifies what is shown so scrolling is preserved
    /// when the same file is re-rendered after a refresh.
    pub fn show_diff(self: &Rc<Self>, key: &str, title: &str, diff: Rc<FileDiff>) {
        let gen = self.generation.get() + 1;
        self.generation.set(gen);

        let same = *self.current_key.borrow() == key;
        let saved_scroll = if same { Some(self.scroll.vadjustment().value()) } else { None };
        *self.current_key.borrow_mut() = key.to_string();

        self.title.set_text(title);
        let (adds, dels) = diff.counts();
        self.add_cnt.set_text(&if adds > 0 { format!("+{adds}") } else { String::new() });
        self.del_cnt.set_text(&if dels > 0 { format!("−{dels}") } else { String::new() });

        if diff.is_binary || diff.lines.is_empty() {
            self.notice.set_visible(false);
            let (icon, t, d) = if diff.is_binary {
                ("image-x-generic-symbolic", "Binary file", "A preview is not available for binary files.")
            } else {
                ("emblem-ok-symbolic", "No textual changes", "This file has no line changes to display.")
            };
            self.status.set_icon_name(Some(icon));
            self.status.set_title(t);
            self.status.set_description(Some(d));
            self.stack.set_visible_child_name("empty");
            return;
        }

        let total = diff.lines.len();
        let shown_cap = total.min(MAX_RENDER_LINES);
        if diff.truncated || total > MAX_RENDER_LINES {
            self.notice.set_text(&format!(
                "Large diff: showing the first {} lines. Open the file in your editor to see everything.",
                shown_cap
            ));
            self.notice.set_visible(true);
        } else if diff.source == DiffSource::Unstaged || diff.source == DiffSource::Staged {
            self.notice.set_visible(false);
        } else {
            self.notice.set_visible(false);
        }

        self.buffer.set_text("");
        self.stack.set_visible_child_name("diff");

        let next = Rc::new(Cell::new(0usize));
        self.render_chunk(&diff, &next, shown_cap);
        if next.get() >= shown_cap {
            self.finish(saved_scroll);
            return;
        }
        let me = self.clone();
        let diff_c = diff.clone();
        glib::idle_add_local(move || {
            if me.generation.get() != gen {
                return glib::ControlFlow::Break;
            }
            me.render_chunk(&diff_c, &next, shown_cap);
            if next.get() >= shown_cap {
                me.finish(saved_scroll);
                glib::ControlFlow::Break
            } else {
                glib::ControlFlow::Continue
            }
        });
    }

    fn finish(&self, saved_scroll: Option<f64>) {
        if let Some(v) = saved_scroll {
            let adj = self.scroll.vadjustment();
            glib::idle_add_local_once(move || adj.set_value(v));
        }
    }

    fn render_chunk(&self, diff: &Rc<FileDiff>, next: &Rc<Cell<usize>>, cap: usize) {
        let start = next.get();
        let end = (start + CHUNK).min(cap);
        let mut it = self.buffer.end_iter();

        for idx in start..end {
            let line = &diff.lines[idx];
            match line.kind {
                DiffLineKind::HunkHeader => {
                    let line_start = it.offset();
                    self.buffer.insert(&mut it, &format!("  {}  ", line.text));
                    // Per-hunk actions live inside the hunk header line.
                    if let Some(hidx) = diff.hunks.iter().position(|h| h.header_line == idx) {
                        if let Some(actions) = self.hunk_actions(diff.source, hidx) {
                            let anchor = self.buffer.create_child_anchor(&mut it);
                            self.view.add_child_at_anchor(&actions, &anchor);
                        }
                    }
                    self.buffer.insert(&mut it, "\n");
                    let s = self.buffer.iter_at_offset(line_start);
                    self.buffer.apply_tag(&self.tag_hunk, &s, &it);
                }
                kind => {
                    let tag = match kind {
                        DiffLineKind::Add => Some(&self.tag_add),
                        DiffLineKind::Delete => Some(&self.tag_del),
                        _ => None,
                    };
                    let sign = match kind {
                        DiffLineKind::Add => '+',
                        DiffLineKind::Delete => '−',
                        _ => ' ',
                    };
                    let old = line.old_no.map(|n| format!("{n:>5}")).unwrap_or_else(|| "     ".into());
                    let new = line.new_no.map(|n| format!("{n:>5}")).unwrap_or_else(|| "     ".into());
                    let gutter = format!("{old} {new}  {sign} ");
                    let mut tags: Vec<&TextTag> = vec![&self.tag_gutter];
                    if let Some(t) = tag {
                        tags.push(t);
                    }
                    self.buffer.insert_with_tags(&mut it, &gutter, &tags);
                    let mut body = String::with_capacity(line.text.len() + 1);
                    body.push_str(&line.text);
                    body.push('\n');
                    match tag {
                        Some(t) => self.buffer.insert_with_tags(&mut it, &body, &[t]),
                        None => self.buffer.insert(&mut it, &body),
                    }
                }
            }
        }
        next.set(end);
    }

    fn hunk_actions(&self, source: DiffSource, hunk: usize) -> Option<GtkBox> {
        let b = GtkBox::new(Orientation::Horizontal, 6);
        b.set_margin_start(8);
        let mk = |label: &str, action: HunkAction, on_hunk: Rc<dyn Fn(usize, HunkAction)>, destructive: bool| {
            let btn = Button::with_label(label);
            btn.add_css_class("ghd-hunk-btn");
            if destructive {
                btn.add_css_class("destructive-action");
            }
            btn.connect_clicked(move |_| on_hunk(hunk, action));
            btn
        };
        match source {
            DiffSource::Unstaged => {
                b.append(&mk("Stage hunk", HunkAction::Stage, self.on_hunk.clone(), false));
                b.append(&mk("Discard hunk", HunkAction::Discard, self.on_hunk.clone(), true));
                Some(b)
            }
            DiffSource::Staged => {
                b.append(&mk("Unstage hunk", HunkAction::Unstage, self.on_hunk.clone(), false));
                Some(b)
            }
            DiffSource::ReadOnly => None,
        }
    }
}
