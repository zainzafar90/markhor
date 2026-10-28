use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use zenro_contract::device::DeviceKind;

use crate::access::device_capability::{Capabilities, Capability};
use crate::access::device_pairing::PendingPairing;
use crate::access::device_record::Device;
use crate::access::device_token::{device_id_of, device_name, hash_matches, new_device_token};
use crate::access::private_file::{lock_private, read_private_json, write_private_json};

const DEVICES_FILE: &str = "devices.json";

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::access) struct DeviceFile {
    pub(in crate::access) devices: Vec<Device>,
    pub(in crate::access) pairings: Vec<PendingPairing>,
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

    change(data_dir, |file| add_device(file, name, now, true, None))
}

pub fn list_devices(data_dir: &Path) -> Result<Vec<Device>, String> {
    Ok(read_private_json::<DeviceFile>(&devices_path(data_dir))?
        .unwrap_or_default()
        .devices)
}

/* false when no device has that id */
pub fn revoke_device(data_dir: &Path, device_id: &str) -> Result<bool, String> {
    let removed = change(data_dir, |file| {
        let before = file.devices.len();

        file.devices.retain(|device| device.device_id != device_id);

        Ok(file.devices.len() < before)
    })?;

    crate::push::ownership::revoke_subscriptions(data_dir, device_id)?;

    Ok(removed)
}

/* false when no device has that id */
pub fn set_device_capability(
    data_dir: &Path,
    device_id: &str,
    capability: Capability,
    enabled: bool,
) -> Result<bool, String> {
    change(data_dir, |file| {
        let Some(device) = file
            .devices
            .iter_mut()
            .find(|device| device.device_id == device_id)
        else {
            return Ok(false);
        };

        device.capabilities.set(capability, enabled);

        Ok(true)
    })
}

pub struct DeviceState {
    pub device_id: String,
    pub capabilities: Capabilities,
    pub owner: bool,
    pub last_seen_unix: Option<u64>,
}

/* None: no active device holds this token */
pub fn device_state(data_dir: &Path, token: &str) -> Result<Option<DeviceState>, String> {
    let Some(device_id) = device_id_of(token) else {
        return Ok(None);
    };

    Ok(list_devices(data_dir)?
        .into_iter()
        .find(|device| device.device_id == device_id && hash_matches(&device.token_sha256, token))
        .map(|device| DeviceState {
            device_id: device.device_id,
            capabilities: device.capabilities,
            owner: device.owner,
            last_seen_unix: device.last_seen_unix,
        }))
}

pub(in crate::access) fn add_device(
    file: &mut DeviceFile,
    name: String,
    now: u64,
    owner: bool,
    kind: Option<DeviceKind>,
) -> Result<Minted, String> {
    let fresh = new_device_token()?;

    file.devices.push(Device {
        device_id: fresh.device_id.clone(),
        name,
        created_at_unix: now,
        token_sha256: fresh.token_sha256,
        capabilities: Capabilities::default(),
        owner,
        last_seen_unix: None,
        kind,
    });

    Ok(Minted {
        device_id: fresh.device_id,
        token: fresh.token,
    })
}

pub(in crate::access) fn change<T>(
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
#[path = "device-store-tests.rs"]
mod tests;
