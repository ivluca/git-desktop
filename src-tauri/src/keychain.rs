//! Secret storage through the Secret Service API (GNOME Keyring / KWallet).
use keyring::Entry;

fn entry(service: &str, account: &str) -> Result<Entry, String> {
    Entry::new(service, account).map_err(|e| e.to_string())
}

#[tauri::command]
pub async fn keychain_set(service: String, account: String, password: String) -> Result<(), String> {
    tokio::task::spawn_blocking(move || entry(&service, &account)?.set_password(&password).map_err(|e| e.to_string()))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn keychain_get(service: String, account: String) -> Result<Option<String>, String> {
    tokio::task::spawn_blocking(move || match entry(&service, &account)?.get_password() {
        Ok(p) => Ok(Some(p)),
        Err(keyring::Error::NoEntry) => Ok(None),
        Err(e) => Err(e.to_string()),
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn keychain_delete(service: String, account: String) -> Result<bool, String> {
    tokio::task::spawn_blocking(move || match entry(&service, &account)?.delete_credential() {
        Ok(()) => Ok(true),
        Err(keyring::Error::NoEntry) => Ok(false),
        Err(e) => Err(e.to_string()),
    })
    .await
    .map_err(|e| e.to_string())?
}
