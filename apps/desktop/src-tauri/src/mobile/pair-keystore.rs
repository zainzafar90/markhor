use crate::mobile::record::{decode, encode};
use crate::mobile::state::Pairing;

const PAIRING_ACCOUNT: &str = "pairing-v2";

pub fn read_pairing() -> Result<Option<Pairing>, String> {
    match tauri_plugin_zenro_android::read_secret(PAIRING_ACCOUNT)? {
        Some(saved) => decode(&saved),
        None => Ok(None),
    }
}

pub fn save_pairing(pairing: &Pairing) -> Result<(), String> {
    restore_pairing(Some(pairing))
}

pub fn restore_pairing(pairing: Option<&Pairing>) -> Result<(), String> {
    let saved = encode(pairing)?;

    tauri_plugin_zenro_android::write_secret(PAIRING_ACCOUNT, &saved)
}
