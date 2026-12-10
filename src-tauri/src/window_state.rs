use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

const FILENAME: &str = ".window-state.json";
const WINDOW_LABEL: &str = "main";
const MIN_WIDTH: u32 = 960;
const MIN_HEIGHT: u32 = 620;
const DEFAULT_WIDTH: u32 = 1555;
const DEFAULT_HEIGHT: u32 = 842;
/// Margin reserved for desktop panels/docks when clamping normal window size.
const MONITOR_MARGIN_W: u32 = 40;
const MONITOR_MARGIN_H: u32 = 80;
/// Ignore Resized events right after restore/unmaximize/exit-fullscreen so Wayland/GTK
/// transition frames do not overwrite the user's saved normal size or trigger loops.
const TRANSITION_GUARD_MS: u64 = 450;

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SavedWindowState {
    #[serde(default)]
    width: u32,
    #[serde(default)]
    height: u32,
    #[serde(default)]
    x: i32,
    #[serde(default)]
    y: i32,
    #[serde(default)]
    maximized: bool,
    #[serde(default)]
    fullscreen: bool,
}

struct InnerState {
    normal_size: PhysicalSize<u32>,
    normal_pos: Option<PhysicalPosition<i32>>,
    was_maximized: bool,
    was_fullscreen: bool,
    last_transition_at: Option<Instant>,
    last_emitted_state: String,
}

pub struct WindowStateManager {
    inner: Mutex<InnerState>,
}

impl Default for WindowStateManager {
    fn default() -> Self {
        Self {
            inner: Mutex::new(InnerState {
                normal_size: PhysicalSize::new(DEFAULT_WIDTH, DEFAULT_HEIGHT),
                normal_pos: None,
                was_maximized: false,
                was_fullscreen: false,
                last_transition_at: None,
                last_emitted_state: "normal".to_string(),
            }),
        }
    }
}

fn state_file_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join(FILENAME))
}

fn monitor_bounds(monitor: Option<&Monitor>) -> Option<(u32, u32)> {
    monitor.map(|m| {
        let s = m.size();
        (s.width, s.height)
    })
}

fn max_normal_bounds_from(mon_bounds: Option<(u32, u32)>) -> (u32, u32) {
    if let Some((mon_w, mon_h)) = mon_bounds {
        let max_w = if mon_w > MIN_WIDTH + MONITOR_MARGIN_W {
            mon_w - MONITOR_MARGIN_W
        } else {
            mon_w.max(MIN_WIDTH)
        };
        let max_h = if mon_h > MIN_HEIGHT + MONITOR_MARGIN_H {
            mon_h - MONITOR_MARGIN_H
        } else {
            mon_h.max(MIN_HEIGHT)
        };
        (max_w, max_h)
    } else {
        (1600, 960)
    }
}

fn max_normal_bounds(monitor: Option<&Monitor>) -> (u32, u32) {
    max_normal_bounds_from(monitor_bounds(monitor))
}

fn fallback_normal_size_from(mon_bounds: Option<(u32, u32)>) -> PhysicalSize<u32> {
    let (max_w, max_h) = max_normal_bounds_from(mon_bounds);
    if let Some((mon_w, mon_h)) = mon_bounds {
        let w = ((mon_w * 81) / 100).clamp(MIN_WIDTH, max_w);
        let h = ((mon_h * 78) / 100).clamp(MIN_HEIGHT, max_h);
        PhysicalSize::new(w, h)
    } else {
        PhysicalSize::new(DEFAULT_WIDTH.min(max_w), DEFAULT_HEIGHT.min(max_h))
    }
}

pub fn sanitize_normal_size_for_bounds(
    width: u32,
    height: u32,
    mon_bounds: Option<(u32, u32)>,
) -> PhysicalSize<u32> {
    if width < MIN_WIDTH || height < MIN_HEIGHT {
        return fallback_normal_size_from(mon_bounds);
    }
    let (max_w, max_h) = max_normal_bounds_from(mon_bounds);
    if let Some((mon_w, mon_h)) = mon_bounds {
        if width >= mon_w || height >= mon_h {
            return fallback_normal_size_from(mon_bounds);
        }
    }
    PhysicalSize::new(width.clamp(MIN_WIDTH, max_w), height.clamp(MIN_HEIGHT, max_h))
}

/// Returns a valid normal (unmaximized) window size that fits inside the current monitor.
/// If the saved size is missing or corrupted (>= monitor bounds, e.g. from Wayland/GTK CSD),
/// falls back to a clean 81% x 78% monitor size.
pub fn sanitize_normal_size(
    width: u32,
    height: u32,
    monitor: Option<&Monitor>,
) -> PhysicalSize<u32> {
    sanitize_normal_size_for_bounds(width, height, monitor_bounds(monitor))
}

fn is_oversized_for_bounds(size: PhysicalSize<u32>, mon_bounds: Option<(u32, u32)>) -> bool {
    if let Some((mon_w, mon_h)) = mon_bounds {
        let near_full_w = mon_w > 20 && size.width >= mon_w - 20;
        let near_full_h = mon_h > 48 && size.height >= mon_h - 48;
        size.width > mon_w || size.height > mon_h || (near_full_w && near_full_h)
    } else {
        false
    }
}

fn is_oversized_for_normal(size: PhysicalSize<u32>, monitor: Option<&Monitor>) -> bool {
    is_oversized_for_bounds(size, monitor_bounds(monitor))
}

fn current_monitor(window: &WebviewWindow) -> Option<Monitor> {
    window
        .current_monitor()
        .ok()
        .flatten()
        .or_else(|| window.primary_monitor().ok().flatten())
        .or_else(|| window.available_monitors().ok().and_then(|m| m.into_iter().next()))
}

fn is_wayland() -> bool {
    std::env::var_os("WAYLAND_DISPLAY").is_some()
}

fn position_intersects_monitors(
    window: &WebviewWindow,
    pos: PhysicalPosition<i32>,
    size: PhysicalSize<u32>,
) -> bool {
    let Ok(monitors) = window.available_monitors() else {
        return false;
    };
    monitors.into_iter().any(|m| {
        let mp = *m.position();
        let ms = *m.size();
        let left = mp.x;
        let right = mp.x + ms.width as i32;
        let top = mp.y;
        let bottom = mp.y + ms.height as i32;
        [
            (pos.x, pos.y),
            (pos.x + size.width as i32, pos.y),
            (pos.x, pos.y + size.height as i32),
            (pos.x + size.width as i32, pos.y + size.height as i32),
        ]
        .into_iter()
        .any(|(x, y)| x >= left && x < right && y >= top && y < bottom)
    })
}

fn compute_window_state_label(window: &WebviewWindow) -> &'static str {
    if window.is_fullscreen().unwrap_or(false) {
        "full-screen"
    } else if window.is_maximized().unwrap_or(false) {
        "maximized"
    } else if window.is_minimized().unwrap_or(false) {
        "minimized"
    } else {
        "normal"
    }
}

fn write_state_file(app: &AppHandle, saved: &SavedWindowState) {
    let Some(path) = state_file_path(app) else {
        return;
    };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let mut map = HashMap::new();
    map.insert(WINDOW_LABEL.to_string(), saved.clone());
    if let Ok(bytes) = serde_json::to_vec_pretty(&map) {
        let _ = std::fs::write(path, bytes);
    }
}

pub fn restore(app: &AppHandle, window: &WebviewWindow) {
    let loaded = state_file_path(app)
        .and_then(|p| std::fs::read(p).ok())
        .and_then(|bytes| serde_json::from_slice::<HashMap<String, SavedWindowState>>(&bytes).ok())
        .and_then(|mut map| map.remove(WINDOW_LABEL));

    let monitor = current_monitor(window);
    let saved = loaded.unwrap_or_default();
    let normal_size = sanitize_normal_size(saved.width, saved.height, monitor.as_ref());

    let mut restored_pos = None;
    if !is_wayland() && (saved.x != 0 || saved.y != 0) {
        let pos = PhysicalPosition::new(saved.x, saved.y);
        if position_intersects_monitors(window, pos, normal_size) {
            let _ = window.set_position(pos);
            restored_pos = Some(pos);
        }
    }

    // Enforce minimum window size so the layout cannot be squished too small.
    let _ = window.set_min_size(Some(PhysicalSize::new(MIN_WIDTH, MIN_HEIGHT)));

    // Set the normal (unmaximized) size before maximizing/fullscreening so the WM/compositor
    // has a valid, screen-bounded restore size.
    let _ = window.set_size(normal_size);

    if saved.maximized {
        let _ = window.maximize();
    }
    if saved.fullscreen {
        let _ = window.set_fullscreen(true);
    }

    let _ = window.show();
    let _ = window.set_focus();

    let state_label = compute_window_state_label(window).to_string();
    let mgr = app.state::<WindowStateManager>();
    {
        let mut inner = mgr.inner.lock().unwrap();
        inner.normal_size = normal_size;
        inner.normal_pos = restored_pos;
        inner.was_maximized = saved.maximized;
        inner.was_fullscreen = saved.fullscreen;
        inner.last_transition_at = Some(Instant::now());
        inner.last_emitted_state = state_label.clone();
    }

    // Rewrite immediately if the on-disk file had out-of-bounds dimensions.
    if saved.width != normal_size.width || saved.height != normal_size.height {
        write_state_file(
            app,
            &SavedWindowState {
                width: normal_size.width,
                height: normal_size.height,
                x: restored_pos.map(|p| p.x).unwrap_or(0),
                y: restored_pos.map(|p| p.y).unwrap_or(0),
                maximized: saved.maximized,
                fullscreen: saved.fullscreen,
            },
        );
    }

    let _ = app.emit("ipc:window-state-changed", serde_json::json!([state_label]));
}

pub fn on_resized(app: &AppHandle, window: &WebviewWindow, size: PhysicalSize<u32>) {
    let is_max = window.is_maximized().unwrap_or(false);
    let is_full = window.is_fullscreen().unwrap_or(false);
    let is_min = window.is_minimized().unwrap_or(false);
    let state_label = compute_window_state_label(window);

    let monitor = current_monitor(window);
    let mgr = app.state::<WindowStateManager>();
    let mut size_to_apply: Option<PhysicalSize<u32>> = None;
    let mut emit_state: Option<String> = None;

    {
        let mut inner = mgr.inner.lock().unwrap();
        if inner.last_emitted_state != state_label {
            inner.last_emitted_state = state_label.to_string();
            emit_state = Some(state_label.to_string());
        }

        if is_min || is_max || is_full {
            inner.was_maximized = is_max;
            inner.was_fullscreen = is_full;
        } else {
            let just_left_full_or_max = inner.was_maximized || inner.was_fullscreen;
            inner.was_maximized = false;
            inner.was_fullscreen = false;

            let in_guard = inner
                .last_transition_at
                .map(|t| t.elapsed() < Duration::from_millis(TRANSITION_GUARD_MS))
                .unwrap_or(false);

            if just_left_full_or_max {
                if !in_guard && is_oversized_for_normal(size, monitor.as_ref()) {
                    inner.last_transition_at = Some(Instant::now());
                    size_to_apply = Some(inner.normal_size);
                } else {
                    inner.last_transition_at = Some(Instant::now());
                }
            } else if !in_guard && size.width >= MIN_WIDTH && size.height >= MIN_HEIGHT {
                // Never call set_size during interactive drag-resizing (causes window flicker).
                // Only record the clamped normal size for future restores.
                let (max_w, max_h) = max_normal_bounds(monitor.as_ref());
                inner.normal_size = PhysicalSize::new(
                    size.width.clamp(MIN_WIDTH, max_w),
                    size.height.clamp(MIN_HEIGHT, max_h),
                );
            }
        }
    }

    if let Some(target) = size_to_apply {
        let _ = window.set_size(target);
    }
    if let Some(label) = emit_state {
        let _ = app.emit("ipc:window-state-changed", serde_json::json!([label]));
    }
}

pub fn on_moved(app: &AppHandle, window: &WebviewWindow, pos: PhysicalPosition<i32>) {
    if is_wayland()
        || window.is_maximized().unwrap_or(false)
        || window.is_fullscreen().unwrap_or(false)
        || window.is_minimized().unwrap_or(false)
    {
        return;
    }
    let mgr = app.state::<WindowStateManager>();
    let mut inner = mgr.inner.lock().unwrap();
    inner.normal_pos = Some(pos);
}

pub fn save(app: &AppHandle) {
    let Some(window) = app.get_webview_window(WINDOW_LABEL) else {
        return;
    };
    let maximized = window.is_maximized().unwrap_or(false);
    let fullscreen = window.is_fullscreen().unwrap_or(false);
    let monitor = current_monitor(&window);

    let mgr = app.state::<WindowStateManager>();
    let (normal_size, normal_pos) = {
        let mut inner = mgr.inner.lock().unwrap();
        let sanitized = sanitize_normal_size(
            inner.normal_size.width,
            inner.normal_size.height,
            monitor.as_ref(),
        );
        inner.normal_size = sanitized;
        (sanitized, inner.normal_pos)
    };

    write_state_file(
        app,
        &SavedWindowState {
            width: normal_size.width,
            height: normal_size.height,
            x: normal_pos.map(|p| p.x).unwrap_or(0),
            y: normal_pos.map(|p| p.y).unwrap_or(0),
            maximized,
            fullscreen,
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resets_corrupted_oversized_state_like_1921x1552() {
        let s = sanitize_normal_size_for_bounds(1921, 1552, Some((1920, 1080)));
        assert_eq!(s, PhysicalSize::new(1555, 842));
    }

    #[test]
    fn resets_fullscreen_size_to_fallback() {
        let s = sanitize_normal_size_for_bounds(1920, 1080, Some((1920, 1080)));
        assert_eq!(s, PhysicalSize::new(1555, 842));
    }

    #[test]
    fn preserves_valid_user_normal_size() {
        let s = sanitize_normal_size_for_bounds(1200, 760, Some((1920, 1080)));
        assert_eq!(s, PhysicalSize::new(1200, 760));
    }

    #[test]
    fn clamps_slightly_tall_normal_size_to_monitor_margin() {
        let s = sanitize_normal_size_for_bounds(1400, 1050, Some((1920, 1080)));
        assert_eq!(s, PhysicalSize::new(1400, 1000));
    }

    #[test]
    fn detects_oversized_after_unmaximize() {
        assert!(is_oversized_for_bounds(
            PhysicalSize::new(1920, 1050),
            Some((1920, 1080))
        ));
        assert!(is_oversized_for_bounds(
            PhysicalSize::new(1921, 1552),
            Some((1920, 1080))
        ));
        assert!(!is_oversized_for_bounds(
            PhysicalSize::new(1555, 842),
            Some((1920, 1080))
        ));
    }
}
