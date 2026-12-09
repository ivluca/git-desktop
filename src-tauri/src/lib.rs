mod git;
mod init;
mod ipc;
mod keychain;

use std::sync::Arc;
use tauri::Manager;

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            if let Some(w) = app.get_webview_window("main") {
                let _ = w.unminimize();
                let _ = w.set_focus();
            }
        }))
        .plugin(tauri_plugin_window_state::Builder::default().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_http::init())
        .manage(Arc::new(git::GitProcs::default()))
        .invoke_handler(tauri::generate_handler![
            init::get_init,
            git::git_spawn,
            git::git_write_stdin,
            git::git_close_stdin,
            git::git_kill,
            ipc::ipc_invoke,
            ipc::js_log,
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
