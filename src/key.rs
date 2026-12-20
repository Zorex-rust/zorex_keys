use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::fs;
use std::path::Path;

pub const PREFIX: &str = "Zorexrust-";

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct KeyInfo {
    pub tier: String,
    pub expires: u64,
    pub hwid: Option<String>,
    pub banned: bool,
}

#[derive(Serialize, Deserialize, Default)]
pub struct KeyStore {
    pub keys: HashMap<String, KeyInfo>,
}

pub fn hwid() -> String {
    let uid = machine_uid::get().unwrap_or_else(|_| "unknown".into());
    let mut h = Sha256::new();
    h.update(uid.as_bytes());
    hex::encode(&h.finalize()[..8])
}

pub fn normalize(key: &str) -> String {
    key.trim().to_string()
}

pub fn is_format_ok(key: &str) -> bool {
    let Some(body) = key.strip_prefix(PREFIX) else { return false; };
    (9..=15).contains(&body.len())
        && body.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

pub fn load_store(path: &Path) -> Result<KeyStore, String> {
    let s = fs::read_to_string(path).map_err(|e| format!("read keys.json: {e}"))?;
    serde_json::from_str(&s).map_err(|e| format!("parse keys.json: {e}"))
}

pub fn save_store(path: &Path, store: &KeyStore) -> Result<(), String> {
    let s = serde_json::to_string_pretty(store).map_err(|e| e.to_string())?;
    fs::write(path, s).map_err(|e| e.to_string())
}

pub fn verify(key: &str, store_path: &Path) -> Result<KeyInfo, String> {
    let key = normalize(key);
    if !is_format_ok(&key) {
        return Err("bad key format".into());
    }
    let mut store = load_store(store_path)?;
    let Some(info) = store.keys.get_mut(&key) else {
        return Err("unknown key".into());
    };
    if info.banned {
        return Err("key banned".into());
    }
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH).unwrap().as_secs();
    if now > info.expires {
        return Err("key expired".into());
    }
    let my_hwid = hwid();
    match &info.hwid {
        None => {
            info.hwid = Some(my_hwid);
            save_store(store_path, &store)?;
        }
        Some(bound) if bound != &my_hwid => {
            return Err("hwid mismatch".into());
        }
        Some(_) => {}
    }
    Ok(info.clone())
}
