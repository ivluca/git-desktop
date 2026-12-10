mod git;
mod init;
mod ipc;
mod keychain;
mod terminal;
mod window_state;

use std::sync::Arc;
use tauri::{Emitter, Manager, WindowEvent};

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, args, _cwd| {
            if let Some(url) = args.iter().find(|a| a.starts_with("x-github-client") || a.starts_with("x-github-desktop-auth") || a.starts_with("x-github-desktop-dev-auth")) {
                let _ = app.emit("url-action-raw", url.clone());
            }
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .on_window_event(move |window, event| match event {
            WindowEvent::CloseRequested { .. } => {
                window_state::save(window.app_handle());
                window.app_handle().state::<Arc<terminal::PtyManager>>().kill_all();
            }
            WindowEvent::Resized(size) if window.label() == "main" => {
                if let Some(w) = window.app_handle().get_webview_window("main") {
                    window_state::on_resized(window.app_handle(), &w, *size);
                }
            }
            WindowEvent::Moved(pos) if window.label() == "main" => {
                if let Some(w) = window.app_handle().get_webview_window("main") {
                    window_state::on_moved(window.app_handle(), &w, *pos);
                }
            }
            WindowEvent::Focused(focused) => {
                let ch = if *focused { "ipc:focus" } else { "ipc:blur" };
                let _ = window.emit(ch, serde_json::json!([]));
            }
            _ => {}
        })
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            if let Some(w) = app.get_webview_window("main") {
                #[cfg(target_os = "linux")]
                if let Ok(gtk_win) = w.gtk_window() {
                    use gtk::prelude::*;
                    gtk_win.set_decorated(false);
                    gtk_win.set_show_menubar(false);
                    let provider = gtk::CssProvider::new();
                    let _ = provider.load_from_data(
                        b"window, window.csd, window.background, window.background.csd, window.solid-csd, decoration, decoration-overlay, .titlebar, .titlebar.default-decoration, headerbar, menubar, eventbox { background-color: transparent; background-image: none; border: none; border-image: none; box-shadow: none; margin: 0; padding: 0; min-height: 0; min-width: 0; }",
                    );
                    gtk_win.style_context().add_provider(
                        &provider,
                        gtk::STYLE_PROVIDER_PRIORITY_USER,
                    );
                    if let Some(tb) = gtk_win.titlebar() {
                        tb.style_context().add_provider(
                            &provider,
                            gtk::STYLE_PROVIDER_PRIORITY_USER,
                        );
                        tb.set_size_request(0, 0);
                        tb.set_no_show_all(true);
                        tb.hide();
                    }
                    for child in gtk_win.children() {
                        if child.is::<gtk::MenuBar>() {
                            child.set_size_request(0, 0);
                            child.set_no_show_all(true);
                            child.hide();
                        }
                    }
                    if let Some(screen) = gtk::prelude::WidgetExt::screen(&gtk_win) {
                        gtk::StyleContext::add_provider_for_screen(
                            &screen,
                            &provider,
                            gtk::STYLE_PROVIDER_PRIORITY_USER,
                        );
                    }
                }
                let _ = w.with_webview(|wv| {
                    use webkit2gtk::{CacheModel, SettingsExt, WebContextExt, WebViewExt};
                    let inner = wv.inner();
                    if let Some(ctx) = inner.context() {
                        ctx.set_cache_model(CacheModel::DocumentViewer);
                    }
                    if let Some(s) = inner.settings() {
                        s.set_enable_page_cache(false);
                        s.set_enable_smooth_scrolling(true);
                    }
                });
                window_state::restore(app.handle(), &w);
            }
            Ok(())
        })
        .manage(Arc::new(git::GitProcs::default()))
        .manage(Arc::new(terminal::PtyManager::default()))
        .manage(window_state::WindowStateManager::default())
        .invoke_handler(tauri::generate_handler![
            init::get_init,
            git::git_exec,
            git::git_spawn,
            git::git_write_stdin,
            git::git_close_stdin,
            git::git_kill,
            ipc::ipc_invoke,
            ipc::js_log,
            ipc::http_fetch,
            keychain::keychain_set,
            keychain::keychain_get,
            keychain::keychain_delete,
            ipc::fs_read,
            ipc::fs_write,
            ipc::fs_exists,
            ipc::fs_mkdir,
            ipc::fs_mkdtemp,
            ipc::fs_remove,
            ipc::fs_readdir,
            ipc::fs_stat,
            terminal::pty_spawn,
            terminal::pty_write,
            terminal::pty_resize,
            terminal::pty_kill,
            terminal::pty_available_shells,
        ])
        .run(tauri::generate_context!())
        .expect("error while running GitHub Desktop");
}
