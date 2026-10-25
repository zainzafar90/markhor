use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::access::device_token::{
    device_id_of, device_name, hash_matches, new_device_token, new_pairing_code, sha256_hex,
};
use crate::access::private_file::{lock_private, read_private_json, write_private_json};

const DEVICES_FILE: &str = "devices.json";
pub const PAIRING_TTL_SECS: u64 = 10 * 60;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Device {
    pub device_id: String,
    pub name: String,
    pub created_at_unix: u64,
    token_sha256: String,
}

/* a one-use code waiting for its device */
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct PendingPairing {
    code_sha256: String,
    name: String,
    expires_at_unix: u64,
}

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceFile {
    devices: Vec<Device>,
    pairings: Vec<PendingPairing>,
}

pub struct Minted {
    pub device_id: String,
    pub token: String,
}

pub fn now_unix() -> Result<u64, String> {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_secs())
        .map_err(|_| "the system clock is before 1970".to_owned())
}

pub fn mint_device(data_dir: &Path, name: &str) -> Result<Minted, String> {
    let name = device_name(name)?;
    let now = now_unix()?;

    change(data_dir, |file| add_device(file, name, now))
}

/* returns the one-use code for the pairing link */
pub fn start_pairing(data_dir: &Path, name: &str, now: u64) -> Result<String, String> {
    let name = device_name(name)?;
    let code = new_pairing_code()?;
    let code_sha256 = sha256_hex(&code);

    change(data_dir, |file| {
        file.pairings
            .retain(|pairing| pairing.expires_at_unix > now);
        file.pairings.push(PendingPairing {
            code_sha256,
            name,
            expires_at_unix: now + PAIRING_TTL_SECS,
        });

        Ok(code)
    })
}

/* None: unknown, used or expired code */
pub fn claim_pairing(data_dir: &Path, code: &str, now: u64) -> Result<Option<Minted>, String> {
    change(data_dir, |file| {
        file.pairings
            .retain(|pairing| pairing.expires_at_unix > now);

        let found = file
            .pairings
            .iter()
            .position(|pairing| hash_matches(&pairing.code_sha256, code));
        let Some(index) = found else {
            return Ok(None);
        };
        let pairing = file.pairings.remove(index);

        add_device(file, pairing.name, now).map(Some)
    })
}

pub fn list_devices(data_dir: &Path) -> Result<Vec<Device>, String> {
    Ok(read_private_json::<DeviceFile>(&devices_path(data_dir))?
        .unwrap_or_default()
        .devices)
}

/* false when no device has that id */
pub fn revoke_device(data_dir: &Path, device_id: &str) -> Result<bool, String> {
    change(data_dir, |file| {
        let before = file.devices.len();

        file.devices.retain(|device| device.device_id != device_id);

        Ok(file.devices.len() < before)
    })
}

pub fn device_is_active(data_dir: &Path, token: &str) -> Result<bool, String> {
    let Some(device_id) = device_id_of(token) else {
        return Ok(false);
    };

    Ok(list_devices(data_dir)?
        .iter()
        .any(|device| device.device_id == device_id && hash_matches(&device.token_sha256, token)))
}

fn add_device(file: &mut DeviceFile, name: String, now: u64) -> Result<Minted, String> {
    let fresh = new_device_token()?;

    file.devices.push(Device {
        device_id: fresh.device_id.clone(),
        name,
        created_at_unix: now,
        token_sha256: fresh.token_sha256,
    });

    Ok(Minted {
        device_id: fresh.device_id,
        token: fresh.token,
    })
}

fn change<T>(
    data_dir: &Path,
    edit: impl FnOnce(&mut DeviceFile) -> Result<T, String>,
) -> Result<T, String> {
    if !data_dir.is_dir() {
        return Err(format!(
            "{} does not exist; start zenro serve once",
            data_dir.display()
        ));
    }

    let path = devices_path(data_dir);
    let _lock = lock_private(&path)?;
    let mut file = read_private_json(&path)?.unwrap_or_default();
    let value = edit(&mut file)?;

    write_private_json(&path, &file)?;

    Ok(value)
}

fn devices_path(data_dir: &Path) -> PathBuf {
    data_dir.join(DEVICES_FILE)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairing_code_works_once_and_never_after_expiry() {
        let dir = tempfile::tempdir().unwrap();
        let code = start_pairing(dir.path(), "phone", 1_000).unwrap();
        let late = start_pairing(dir.path(), "tablet", 1_000).unwrap();
        let minted = claim_pairing(dir.path(), &code, 1_001).unwrap().unwrap();

        assert!(device_is_active(dir.path(), &minted.token).unwrap());
        assert!(claim_pairing(dir.path(), &code, 1_002).unwrap().is_none());
        assert!(
            claim_pairing(dir.path(), &late, 1_000 + PAIRING_TTL_SECS)
                .unwrap()
                .is_none()
        );
    }

    #[test]
    fn revoked_device_stops_matching_and_others_stay() {
        let dir = tempfile::tempdir().unwrap();
        let kept = mint_device(dir.path(), "hub").unwrap();
        let gone = mint_device(dir.path(), "old phone").unwrap();

        assert!(revoke_device(dir.path(), &gone.device_id).unwrap());
        assert!(!revoke_device(dir.path(), &gone.device_id).unwrap());
        assert!(!device_is_active(dir.path(), &gone.token).unwrap());
        assert!(device_is_active(dir.path(), &kept.token).unwrap());
    }
}
