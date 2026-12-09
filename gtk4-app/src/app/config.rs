use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ThemePref {
    #[default]
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub repositories: Vec<String>,
    pub selected_repo: Option<String>,
    #[serde(default)]
    pub theme: ThemePref,
    #[serde(default = "default_w")]
    pub window_width: i32,
    #[serde(default = "default_h")]
    pub window_height: i32,
    #[serde(default = "default_zoom")]
    pub zoom: f64,
    #[serde(default)]
    pub hide_whitespace: bool,
    #[serde(default)]
    pub github_user: Option<String>,
    #[serde(default = "default_sidebar")]
    pub sidebar_width: i32,
}

fn default_zoom() -> f64 {
    1.0
}
fn default_sidebar() -> i32 {
    340
}

fn default_w() -> i32 {
    1180
}
fn default_h() -> i32 {
    760
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            repositories: Vec::new(),
            selected_repo: None,
            theme: ThemePref::System,
            window_width: 1180,
            window_height: 760,
            zoom: 1.0,
            hide_whitespace: false,
            github_user: None,
            sidebar_width: 340,
        }
    }
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| dirs::home_dir().unwrap_or_default().join(".config"))
        .join("github-desktop-lite")
}

fn state_path() -> PathBuf {
    config_dir().join("state.json")
}

impl AppConfig {
    pub fn load() -> Self {
        let p = state_path();
        std::fs::read_to_string(&p)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }

    pub fn save(&self) {
        let dir = config_dir();
        let _ = std::fs::create_dir_all(&dir);
        if let Ok(json) = serde_json::to_string_pretty(self) {
            let _ = std::fs::write(state_path(), json);
        }
    }

    pub fn add_repo(&mut self, path: &str) {
        if !self.repositories.iter().any(|r| r == path) {
            self.repositories.push(path.to_string());
        }
        self.selected_repo = Some(path.to_string());
        self.save();
    }

    pub fn remove_repo(&mut self, path: &str) {
        self.repositories.retain(|r| r != path);
        if self.selected_repo.as_deref() == Some(path) {
            self.selected_repo = self.repositories.first().cloned();
        }
        self.save();
    }
}

pub fn gsettings_font(key: &str) -> Option<String> {
    let out = std::process::Command::new("gsettings")
        .args(["get", "org.gnome.desktop.interface", key])
        .output()
        .ok()?;
    let raw = String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string();
    if raw.is_empty() {
        return None;
    }
    let name = raw
        .split(" weight=")
        .next()
        .unwrap_or(&raw)
        .split(" @")
        .next()
        .unwrap_or(&raw)
        .trim()
        .trim_end_matches(|c: char| c.is_ascii_digit() || c == '.' || c == ' ')
        .trim();
    if name.is_empty() {
        None
    } else {
        Some(name.to_string())
    }
}
