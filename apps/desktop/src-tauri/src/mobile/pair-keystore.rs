use std::sync::Mutex;

use crate::mobile::record::{decode, encode};
use crate::mobile::state::Pairing;
use crate::mobile::vault::{CORRUPT_MARKER, prepare_storage};

const PAIRING_ACCOUNT: &str = "pairing-v2";
const PROBE_ACCOUNT: &str = "probe-v1";

pub fn read_pairing() -> Result<Option<Pairing>, String> {
    match tauri_plugin_markhor_android::read_secret(PAIRING_ACCOUNT)? {
        Some(saved) => decode(&saved).map_err(|error| format!("{CORRUPT_MARKER}: {error}")),
        None => Ok(None),
    }
}

pub fn save_pairing(pairing: &Pairing) -> Result<(), String> {
    restore_pairing(Some(pairing))
}

pub fn restore_pairing(pairing: Option<&Pairing>) -> Result<(), String> {
    let saved = encode(pairing)?;

    tauri_plugin_markhor_android::write_secret(PAIRING_ACCOUNT, &saved)
}

fn probe() -> Result<(), String> {
    tauri_plugin_markhor_android::write_secret(PROBE_ACCOUNT, "ok")?;

    match tauri_plugin_markhor_android::read_secret(PROBE_ACCOUNT)?.as_deref() {
        Some("ok") => Ok(()),
        _ => Err("Secure storage did not return what it saved.".to_owned()),
    }
}

pub fn prepare_pairing_storage(gate: &Mutex<()>) -> Result<(), String> {
    prepare_storage(
        gate,
        read_pairing,
        tauri_plugin_markhor_android::reset_vault,
        probe,
    )
}
