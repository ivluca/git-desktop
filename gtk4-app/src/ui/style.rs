use crate::app::config::{gsettings_font, ThemePref};
use gtk4::{gdk::Display, CssProvider, STYLE_PROVIDER_PRIORITY_USER};
use libadwaita as adw;
use std::cell::RefCell;

struct Palette {
    accent: &'static str,
    accent_hover: &'static str,
    add: &'static str,
    del: &'static str,
    warn: &'static str,
    info: &'static str,
}

const LIGHT: Palette = Palette {
    accent: "#0969da",
    accent_hover: "#0860ca",
    add: "#1a7f37",
    del: "#cf222e",
    warn: "#9a6700",
    info: "#8250df",
};
const DARK: Palette = Palette {
    accent: "#2f81f7",
    accent_hover: "#4493f8",
    add: "#3fb950",
    del: "#f85149",
    warn: "#d29922",
    info: "#a371f7",
};

fn css(p: &Palette, zoom: f64, sans: Option<&str>, mono: Option<&str>) -> String {
    let base = 13.0 * zoom;
    let small = 11.5 * zoom;
    let code = 13.0 * zoom;
    let mut c = format!(
        r#"
@define-color ghd_accent {accent};
@define-color ghd_add {add};
@define-color ghd_del {del};
@define-color accent_bg_color {accent};
@define-color accent_color {accent};

/* Standardized 3-tier typography & zero stray shadows */
window.ghd-window, window.ghd-window .ghd-root {{
  font-size: {base}px;
}}

window.ghd-window headerbar {{
  box-shadow: none;
  border-bottom: 1px solid alpha(currentColor, 0.12);
  min-height: 46px;
}}

/* ---- Unified Checkboxes (override Yaru's oversized round checks) ------ */
window.ghd-window checkbutton {{
  padding: 0;
  min-height: 0;
  min-width: 0;
}}
window.ghd-window checkbutton > check {{
  min-width: 14px;
  min-height: 14px;
  padding: 0;
  margin: 0;
  border-radius: 3px;
  border: 1.5px solid alpha(currentColor, 0.42);
  background-color: @view_bg_color;
  background-image: none;
  box-shadow: none;
  -gtk-icon-size: 11px;
}}
window.ghd-window checkbutton > check:hover {{
  border-color: @ghd_accent;
}}
window.ghd-window checkbutton > check:checked,
window.ghd-window checkbutton > check:indeterminate {{
  background-color: @ghd_accent;
  border-color: @ghd_accent;
  color: #ffffff;
}}

/* ---- Header Bar Buttons ------------------------------------------------ */
window.ghd-window .ghd-hdr-btn {{
  padding: 4px 12px 4px 8px;
  min-height: 36px;
  border-radius: 5px;
  background: transparent;
  border: 1px solid transparent;
  box-shadow: none;
}}
window.ghd-window .ghd-hdr-btn:hover {{
  background: alpha(currentColor, 0.08);
}}
window.ghd-window .ghd-hdr-btn:active,
window.ghd-window .ghd-hdr-btn:checked {{
  background: alpha(currentColor, 0.14);
}}
window.ghd-window .ghd-hdr-btn:disabled {{ opacity: 0.45; }}
window.ghd-window .ghd-hdr-btn .cap {{ font-size: {small}px; opacity: 0.62; }}
window.ghd-window .ghd-hdr-btn .val {{ font-size: {base}px; font-weight: 600; }}
window.ghd-window .ghd-hdr-btn image {{ opacity: 0.78; }}
.ghd-vsep {{ min-width: 1px; margin: 9px 4px; background: alpha(currentColor, 0.12); }}

/* ---- Sidebar & Tabs ---------------------------------------------------- */
.ghd-sidebar {{
  background-color: @window_bg_color;
  border-right: 1px solid alpha(currentColor, 0.12);
}}

.ghd-tabs {{
  border-bottom: 1px solid alpha(currentColor, 0.12);
  padding: 0 4px;
}}
window.ghd-window .ghd-tab {{
  border-radius: 0;
  border: none;
  box-shadow: none;
  background: transparent;
  padding: 9px 12px;
  min-height: 0;
  font-size: {base}px;
  border-bottom: 2px solid transparent;
  font-weight: 500;
  opacity: 0.72;
}}
window.ghd-window .ghd-tab:hover {{ opacity: 1; background: alpha(currentColor, 0.04); }}
window.ghd-window .ghd-tab.active {{
  border-bottom-color: @ghd_accent;
  font-weight: 700;
  opacity: 1;
}}
.ghd-pill {{
  border-radius: 9px;
  padding: 0 7px;
  font-size: {small}px;
  font-weight: 700;
  background: alpha(currentColor, 0.12);
}}
.ghd-tab.active .ghd-pill {{ background: @ghd_accent; color: #ffffff; }}

.ghd-selectall {{
  padding: 6px 10px;
  min-height: 32px;
  border-bottom: 1px solid alpha(currentColor, 0.08);
}}
.ghd-selectall label {{ font-size: {base}px; font-weight: 600; }}

/* ---- Unified Secondary / Small Buttons --------------------------------- */
window.ghd-window button.ghd-linkbtn {{
  padding: 3px 10px;
  min-height: 26px;
  border-radius: 5px;
  font-size: {small}px;
  font-weight: 500;
  border: 1px solid alpha(currentColor, 0.18);
  background-color: @view_bg_color;
  background-image: none;
  box-shadow: none;
}}
window.ghd-window button.ghd-linkbtn:hover {{
  background: alpha(currentColor, 0.06);
}}
window.ghd-window button.ghd-linkbtn:checked {{
  background: alpha(@ghd_accent, 0.14);
  border-color: @ghd_accent;
  color: @ghd_accent;
}}
window.ghd-window button.ghd-linkbtn:disabled {{ opacity: 0.4; }}

/* ---- Lists (consistent blue selection, no Yaru teal) ------------------- */
window.ghd-window listview.ghd-list {{
  background-color: @view_bg_color;
  background-image: none;
  padding: 4px 0;
}}
window.ghd-window listview.ghd-list > row {{
  padding: 0;
  margin: 1px 6px;
  border-radius: 5px;
  min-height: 0;
  background: transparent;
}}
window.ghd-window listview.ghd-list > row:hover {{
  background: alpha(currentColor, 0.05);
}}
window.ghd-window listview.ghd-list > row:selected,
window.ghd-window listview.ghd-list > row:selected:focus {{
  background-color: alpha(@ghd_accent, 0.15);
  background-image: none;
  color: inherit;
}}
window.ghd-window listview.ghd-list > row:selected:hover {{
  background: alpha(@ghd_accent, 0.21);
}}
.ghd-row {{ padding: 4px 8px; min-height: 26px; font-size: {base}px; }}
.ghd-row-hist {{ padding: 7px 8px; }}
.ghd-dim {{ opacity: 0.65; }}
.ghd-small {{ font-size: {small}px; }}

.ghd-st {{
  font-weight: 700;
  font-size: {small}px;
  min-width: 18px;
  padding: 1px 0;
  border-radius: 4px;
}}
.ghd-st-mod  {{ color: {warn};  background: alpha({warn}, 0.14); }}
.ghd-st-add  {{ color: {add};   background: alpha({add}, 0.14); }}
.ghd-st-unt  {{ color: {add};   background: alpha({add}, 0.14); }}
.ghd-st-del  {{ color: {del};   background: alpha({del}, 0.14); }}
.ghd-st-ren  {{ color: {info};  background: alpha({info}, 0.14); }}
.ghd-st-conf {{ color: #ffffff; background: {del}; }}

.ghd-avatar {{
  min-width: 28px; min-height: 28px; border-radius: 14px;
  font-weight: 700; font-size: {small}px; color: #ffffff;
}}
.ghd-av-0 {{ background: #6e5bd6; }} .ghd-av-1 {{ background: #1f8a70; }}
.ghd-av-2 {{ background: #c2410c; }} .ghd-av-3 {{ background: #2563eb; }}
.ghd-av-4 {{ background: #b4236f; }} .ghd-av-5 {{ background: #7a8a00; }}
.ghd-av-6 {{ background: #0e7490; }} .ghd-av-7 {{ background: #9333ea; }}

/* ---- Commit Box (matching Summary + Description inputs) ---------------- */
.ghd-commit-box {{
  padding: 10px;
  border-top: 1px solid alpha(currentColor, 0.12);
  background: @window_bg_color;
}}
window.ghd-window .ghd-commit-box entry {{
  min-height: 34px;
  padding: 0 8px;
  font-size: {base}px;
  border-radius: 5px;
  background-color: @view_bg_color;
  background-image: none;
  border: 1px solid alpha(currentColor, 0.22);
  box-shadow: none;
  outline: none;
}}
window.ghd-window .ghd-commit-box entry:focus-within {{
  border-color: @ghd_accent;
}}
window.ghd-window .ghd-commit-box scrolledwindow {{
  border-radius: 5px;
  border: 1px solid alpha(currentColor, 0.22);
  background-color: @view_bg_color;
  background-image: none;
  box-shadow: none;
}}
window.ghd-window .ghd-commit-box scrolledwindow:focus-within {{
  border-color: @ghd_accent;
}}
window.ghd-window .ghd-commit-box textview {{
  background: transparent;
  font-size: {base}px;
  padding: 6px 8px;
}}

window.ghd-window button.ghd-primary {{
  background: @ghd_accent;
  color: #ffffff;
  font-size: {base}px;
  font-weight: 600;
  border: 1px solid alpha(black, 0.14);
  border-radius: 5px;
  box-shadow: none;
  padding: 6px 14px;
  min-height: 32px;
}}
window.ghd-window button.ghd-primary:hover {{ background: {accent_hover}; }}
window.ghd-window button.ghd-primary:disabled {{ opacity: 0.42; }}

.ghd-undo {{
  padding: 6px 8px;
  background: alpha(@ghd_accent, 0.10);
  border: 1px solid alpha(@ghd_accent, 0.22);
  border-radius: 5px;
  margin-bottom: 4px;
}}

/* ---- Diff Panel & Compact Inline Hunk Buttons -------------------------- */
.ghd-diff-header {{
  padding: 5px 12px;
  min-height: 34px;
  border-bottom: 1px solid alpha(currentColor, 0.12);
  background: @window_bg_color;
}}
.ghd-diff-title {{ font-size: {base}px; font-weight: 600; }}
.ghd-cnt-add {{ color: @ghd_add; font-size: {small}px; font-weight: 700; }}
.ghd-cnt-del {{ color: @ghd_del; font-size: {small}px; font-weight: 700; }}
.ghd-diff-text, .ghd-diff-text text {{ font-size: {code}px; }}

window.ghd-window button.ghd-hunk-btn {{
  padding: 1px 8px;
  min-height: 18px;
  min-width: 0;
  padding: 1px 7px;
  margin: 0;
  font-size: 11px;
  font-weight: 500;
  border-radius: 4px;
  border: 1px solid alpha(currentColor, 0.18);
  background-color: @view_bg_color;
  background-image: none;
  box-shadow: none;
}}
window.ghd-window button.ghd-hunk-btn:hover {{
  background: alpha(currentColor, 0.06);
}}
window.ghd-window button.ghd-hunk-btn.destructive-action {{
  color: @ghd_del;
  border-color: alpha(@ghd_del, 0.4);
}}
window.ghd-window button.ghd-hunk-btn.destructive-action:hover {{
  background: alpha(@ghd_del, 0.10);
}}

.ghd-notice {{
  padding: 6px 12px;
  background: alpha({warn}, 0.12);
  color: {warn};
  font-size: {small}px;
  font-weight: 600;
}}

.ghd-commit-head {{
  padding: 10px 14px;
  border-bottom: 1px solid alpha(currentColor, 0.12);
  background: @window_bg_color;
}}
.ghd-commit-title {{ font-weight: 700; font-size: {base}px; }}
.ghd-files-panel {{ border-right: 1px solid alpha(currentColor, 0.12); min-width: 220px; }}

/* ---- Footer & Popovers ------------------------------------------------- */
.ghd-footer {{
  padding: 3px 12px;
  min-height: 22px;
  font-size: {small}px;
  border-top: 1px solid alpha(currentColor, 0.10);
  background: @window_bg_color;
}}
popover.ghd-pop > contents {{
  padding: 0;
  border-radius: 6px;
  border: 1px solid alpha(currentColor, 0.15);
  box-shadow: 0 3px 10px alpha(black, 0.14);
}}
.ghd-pop-list row {{ border-radius: 4px; margin: 1px 4px; padding: 6px 8px; }}
"#,
        accent = p.accent,
        accent_hover = p.accent_hover,
        add = p.add,
        del = p.del,
        warn = p.warn,
        info = p.info,
        base = base,
        small = small,
        code = code,
    );
    if let Some(sans) = sans {
        c.push_str(&format!("\nwindow.ghd-window, .ghd-root {{ font-family: \"{sans}\", sans-serif; }}\n"));
    }
    let mono = mono.map(|m| format!("\"{m}\", monospace")).unwrap_or_else(|| "monospace".into());
    c.push_str(&format!("\n.ghd-diff-text, .ghd-mono {{ font-family: {mono}; }}\n"));
    c
}

thread_local! {
    static PROVIDER: RefCell<Option<CssProvider>> = const { RefCell::new(None) };
    static ZOOM: RefCell<f64> = const { RefCell::new(1.0) };
}

fn reload() {
    let dark = adw::StyleManager::default().is_dark();
    let zoom = ZOOM.with(|z| *z.borrow());
    let text = css(
        if dark { &DARK } else { &LIGHT },
        zoom,
        gsettings_font("font-name").as_deref(),
        gsettings_font("monospace-font-name").as_deref(),
    );
    let Some(display) = Display::default() else { return };
    PROVIDER.with(|p| {
        let mut p = p.borrow_mut();
        if let Some(old) = p.take() {
            gtk4::style_context_remove_provider_for_display(&display, &old);
        }
        let provider = CssProvider::new();
        provider.load_from_string(&text);
        gtk4::style_context_add_provider_for_display(&display, &provider, STYLE_PROVIDER_PRIORITY_USER + 1);
        *p = Some(provider);
    });
}

pub fn install_css(zoom: f64) {
    ZOOM.with(|z| *z.borrow_mut() = zoom);
    reload();
    adw::StyleManager::default().connect_dark_notify(|_| reload());
}

pub fn set_zoom(zoom: f64) {
    ZOOM.with(|z| *z.borrow_mut() = zoom.clamp(0.7, 2.0));
    reload();
}

pub fn apply_theme(pref: ThemePref) {
    adw::StyleManager::default().set_color_scheme(match pref {
        ThemePref::System => adw::ColorScheme::Default,
        ThemePref::Light => adw::ColorScheme::ForceLight,
        ThemePref::Dark => adw::ColorScheme::ForceDark,
    });
}
