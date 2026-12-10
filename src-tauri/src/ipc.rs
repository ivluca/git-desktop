//! Maps the Electron IPC channels used by the renderer onto Tauri/Rust.

static THEME_SOURCE: std::sync::Mutex<String> = std::sync::Mutex::new(String::new());
use serde_json::{json, Value};
use std::path::PathBuf;
use tauri::{AppHandle, Emitter, Manager};
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_opener::OpenerExt;

fn user_data() -> PathBuf {
    dirs::config_dir().unwrap_or_default().join(crate::init::APP_DIR)
}

fn str_arg(args: &[Value], i: usize) -> String {
    args.get(i).and_then(|v| v.as_str()).unwrap_or_default().to_string()
}

#[tauri::command]
pub async fn ipc_invoke(app: AppHandle, channel: String, args: Vec<Value>) -> Result<Value, String> {
    let win = app.get_webview_window("main");
    Ok(match channel.as_str() {
        // ---- fire-and-forget notifications from the renderer --------------
        "renderer-ready" | "dialog-did-open" | "update-menu-state" | "get-app-menu"
        | "update-preferred-app-menu-item-labels" | "select-all-window-contents"
        | "uncaught-exception" | "send-error-report" | "will-quit" | "will-quit-even-if-updating"
        | "execute-menu-item-by-id" => Value::Null,
        "set-native-theme-source" => {
            let src = str_arg(&args, 0);
            *THEME_SOURCE.lock().unwrap() = if src.is_empty() { "system".into() } else { src };
            let _ = app.emit("ipc:native-theme-updated", json!([]));
            Value::Null
        }
        "set-window-zoom-factor" => { if let Some(w) = win { let _ = w.set_zoom(args.get(0).and_then(|v| v.as_f64()).unwrap_or(1.0)); } Value::Null }
        "toggle-fullscreen" => { if let Some(w) = win { let f = w.is_fullscreen().unwrap_or(false); let _ = w.set_fullscreen(!f); } Value::Null }

        // ---- window ------------------------------------------------------
        "minimize-window" => { if let Some(w) = win { let _ = w.minimize(); } Value::Null }
        "maximize-window" => { if let Some(w) = win { let _ = w.maximize(); } Value::Null }
        "unmaximize-window" => { if let Some(w) = win { let _ = w.unmaximize(); } Value::Null }
        "close-window" | "quit-app" => {
            crate::window_state::save(&app);
            app.state::<std::sync::Arc<crate::terminal::PtyManager>>().kill_all();
            app.exit(0);
            Value::Null
        }
        "restart-app" => { app.restart(); }
        "focus-window" => { if let Some(w) = win { let _ = w.set_focus(); } Value::Null }
        "is-window-focused" => json!(win.map(|w| w.is_focused().unwrap_or(false)).unwrap_or(false)),
        "is-window-maximized" => json!(win.map(|w| w.is_maximized().unwrap_or(false)).unwrap_or(false)),
        "get-current-window-state" => {
            let w = win.ok_or("no window")?;
            json!(if w.is_fullscreen().unwrap_or(false) { "full-screen" }
                  else if w.is_maximized().unwrap_or(false) { "maximized" }
                  else if w.is_minimized().unwrap_or(false) { "minimized" }
                  else { "normal" })
        }
        "get-current-window-zoom-factor" => json!(1.0),

        // ---- app info ----------------------------------------------------
        "get-path" => json!(crate::init::get_init()["paths"][str_arg(&args, 0)].clone()),
        "get-app-path" => json!(std::env::current_exe().unwrap_or_default().parent().map(|p| p.to_string_lossy().to_string())),
        "get-app-architecture" => json!(if cfg!(target_arch = "aarch64") { "arm64" } else { "x64" }),
        "is-in-application-folder" => Value::Null,
        "resolve-proxy" => json!("DIRECT"),
        "check-for-updates" => Value::Null,
        "should-use-dark-colors" => {
            let src = THEME_SOURCE.lock().unwrap().clone();
            let dark = match src.as_str() {
                "dark" => true,
                "light" => false,
                _ => std::process::Command::new("gsettings")
                    .args(["get", "org.gnome.desktop.interface", "color-scheme"])
                    .output()
                    .ok()
                    .map(|o| String::from_utf8_lossy(&o.stdout).contains("dark"))
                    .unwrap_or(false),
            };
            json!(dark)
        }

        // ---- persisted small values -------------------------------------
        "get-guid" | "save-guid" | "get-title-bar-style" | "save-title-bar-style" => {
            let (file, default) = if channel.ends_with("guid") { (".guid", String::new()) } else { (".title-bar-style", "custom".to_string()) };
            let p = user_data().join(file);
            if channel.starts_with("save") {
                let _ = std::fs::write(&p, str_arg(&args, 0));
                Value::Null
            } else {
                let v = std::fs::read_to_string(&p).unwrap_or(default);
                json!(v)
            }
        }

        // ---- shell integration ------------------------------------------
        "open-external" => json!(app.opener().open_url(str_arg(&args, 0), None::<&str>).is_ok()),
        "unsafe-open-directory" | "show-item-in-folder" => {
            let p = PathBuf::from(str_arg(&args, 0));
            let dir = if p.is_dir() { p } else { p.parent().map(|x| x.to_path_buf()).unwrap_or_default() };
            let _ = app.opener().open_path(dir.to_string_lossy(), None::<&str>);
            Value::Null
        }
        "move-to-trash" => {
            std::process::Command::new("gio").args(["trash", &str_arg(&args, 0)]).status().map_err(|e| e.to_string())?;
            Value::Null
        }

        // ---- dialogs -----------------------------------------------------
        "show-open-dialog" => {
            let props = args.get(0).and_then(|o| o.get("properties")).cloned().unwrap_or(json!([]));
            let dir = props.as_array().map(|a| a.iter().any(|v| v == "openDirectory")).unwrap_or(false);
            let d = app.dialog().file();
            let picked = if dir { d.blocking_pick_folder() } else { d.blocking_pick_file() };
            json!(picked.map(|p| p.to_string()))
        }
        "show-save-dialog" => json!(app.dialog().file().blocking_save_file().map(|p| p.to_string())),

        // ---- notifications (stubbed until the notification plugin lands) --
        "get-notifications-permission" => json!("granted"),
        "request-notifications-permission" => json!(true),
                "show-notification" => {
            let title = str_arg(&args, 0);
            let body = str_arg(&args, 1);
            let _ = std::process::Command::new("notify-send")
                .args(["-a", "GitHub Desktop", &title, &body])
                .spawn();
            Value::Null
        }

        // ---- misc ---------------------------------------------------------
        "update-accounts" => Value::Null,
        "log" => {
            if std::env::var("GHD_LOG").is_ok() { eprintln!("[renderer-log] {:?}", args); }
            Value::Null
        }

        other => {
            eprintln!("[ipc] unhandled channel: {other}");
            let _ = app.emit("ipc-unhandled", other);
            Value::Null
        }
    })
}

// ---- fs helpers for the renderer's fs shim --------------------------------
use base64::{engine::general_purpose::STANDARD as B64, Engine};

#[tauri::command]
pub async fn fs_read(path: String) -> Result<String, String> {
    tokio::fs::read(&path).await.map(|b| B64.encode(b)).map_err(|e| format!("ENOENT: {e}"))
}
#[tauri::command]
pub async fn fs_write(path: String, data_b64: String) -> Result<(), String> {
    let data = B64.decode(data_b64).map_err(|e| e.to_string())?;
    if let Some(p) = std::path::Path::new(&path).parent() { let _ = tokio::fs::create_dir_all(p).await; }
    tokio::fs::write(&path, data).await.map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn fs_exists(path: String) -> bool { tokio::fs::try_exists(&path).await.unwrap_or(false) }
#[tauri::command]
pub async fn fs_mkdir(path: String) -> Result<(), String> { tokio::fs::create_dir_all(&path).await.map_err(|e| e.to_string()) }
#[tauri::command]
pub async fn fs_remove(path: String) -> Result<(), String> {
    let p = std::path::Path::new(&path);
    if p.is_dir() { tokio::fs::remove_dir_all(p).await } else { tokio::fs::remove_file(p).await }.map_err(|e| e.to_string())
}
#[tauri::command]
pub async fn fs_readdir(path: String) -> Result<Vec<String>, String> {
    let mut rd = tokio::fs::read_dir(&path).await.map_err(|e| e.to_string())?;
    let mut out = vec![];
    while let Ok(Some(e)) = rd.next_entry().await { out.push(e.file_name().to_string_lossy().to_string()); }
    Ok(out)
}
#[tauri::command]
pub async fn fs_stat(path: String) -> Result<Value, String> {
    let m = tokio::fs::metadata(&path).await.map_err(|e| format!("ENOENT: {e}"))?;
    let mtime = m.modified().ok().and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok()).map(|d| d.as_millis() as f64).unwrap_or(0.0);
    Ok(json!({ "size": m.len(), "isDir": m.is_dir(), "mtimeMs": mtime }))
}

#[tauri::command]
pub fn js_log(kind: String, msg: String) {
    eprintln!("[js:{kind}] {msg}");
}

#[tauri::command]
pub async fn fs_mkdtemp(prefix: String) -> Result<String, String> {
    use std::time::{SystemTime, UNIX_EPOCH};
    let n = SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(0);
    for i in 0..100u32 {
        let p = format!("{prefix}{:06x}", (n.wrapping_add(i.wrapping_mul(7919))) & 0xff_ffff);
        if tokio::fs::create_dir(&p).await.is_ok() { return Ok(p); }
    }
    Err("mkdtemp: could not create a unique directory".into())
}

#[tauri::command]
pub async fn http_fetch(
    url: String,
    method: Option<String>,
    headers: Option<std::collections::HashMap<String, String>>,
    body: Option<String>,
) -> Result<Value, String> {
    use std::sync::OnceLock;
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    let client = CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .user_agent(concat!("github-desktop/", env!("CARGO_PKG_VERSION")))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    });

    let m = reqwest::Method::from_bytes(method.as_deref().unwrap_or("GET").as_bytes())
        .map_err(|e| e.to_string())?;
    let mut req = client.request(m, &url);
    if let Some(hdrs) = headers {
        for (k, v) in hdrs {
            req = req.header(k, v);
        }
    }
    if let Some(b) = body {
        req = req.body(b);
    }
    let resp = req.send().await.map_err(|e| format!("http_fetch: {e:?}"))?;
    let status = resp.status().as_u16();
    let mut resp_hdrs = serde_json::Map::new();
    for (k, v) in resp.headers() {
        if let Ok(vs) = v.to_str() {
            resp_hdrs.insert(k.as_str().to_string(), json!(vs));
        }
    }
    let bytes = resp.bytes().await.map_err(|e| format!("http_fetch body: {e}"))?;
    Ok(json!({
        "status": status,
        "headers": resp_hdrs,
        "bodyB64": B64.encode(&bytes),
    }))
}
