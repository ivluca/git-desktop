use keyring::Entry;

const SERVICE: &str = "GitHub Desktop Lite: github.com";

pub fn save_token(username: &str, token: &str) -> Result<(), String> {
    Entry::new(SERVICE, username)
        .map_err(|e| e.to_string())?
        .set_password(token)
        .map_err(|e| e.to_string())
}

pub fn load_token(username: &str) -> Option<String> {
    Entry::new(SERVICE, username).ok()?.get_password().ok()
}

pub fn delete_token(username: &str) -> Result<(), String> {
    match Entry::new(SERVICE, username).map_err(|e| e.to_string())?.delete_credential() {
        Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
        Err(e) => Err(e.to_string()),
    }
}
