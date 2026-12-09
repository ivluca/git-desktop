mod git;
mod init;
mod ipc;
mod keychain;

use std::sync::Arc;
use tauri::{Emitter, Manager};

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
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            if let Some(w) = app.get_webview_window("main") {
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
            }
            Ok(())
        })
        .manage(Arc::new(git::GitProcs::default()))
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
        ])
        .run(tauri::generate_context!())
        .expect("error while running GitHub Desktop Lite");
}
