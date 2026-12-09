//! Static info the renderer needs synchronously (Electron's app.getPath etc).
use serde_json::{json, Value};
use std::collections::HashMap;

pub const APP_DIR: &str = "github-desktop-lite";

#[tauri::command]
pub fn get_init() -> Value {
    let home = dirs::home_dir().unwrap_or_default();
    let cfg = dirs::config_dir().unwrap_or_else(|| home.join(".config")).join(APP_DIR);
    let data = dirs::data_dir().unwrap_or_else(|| home.join(".local/share")).join(APP_DIR);
    let _ = std::fs::create_dir_all(&cfg);
    let _ = std::fs::create_dir_all(&data);
    let s = |p: &std::path::Path| p.to_string_lossy().to_string();
    let mut paths: HashMap<&str, String> = HashMap::new();
    paths.insert("home", s(&home));
    paths.insert("appData", s(&dirs::config_dir().unwrap_or_default()));
    paths.insert("userData", s(&cfg));
    paths.insert("logs", s(&data.join("logs")));
    paths.insert("temp", std::env::temp_dir().to_string_lossy().to_string());
    paths.insert("documents", s(&dirs::document_dir().unwrap_or_else(|| home.join("Documents"))));
    paths.insert("exe", s(&std::env::current_exe().unwrap_or_default()));
    let env: HashMap<String, String> = std::env::vars().collect();
    json!({
        "version": env!("CARGO_PKG_VERSION"),
        "platform": "linux",
        "arch": std::env::consts::ARCH,
        "homeDir": s(&home),
        "tmpDir": std::env::temp_dir().to_string_lossy(),
        "paths": paths,
        "env": env,
        "pathSep": "/",
    })
}
