use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use markhor_contract::device::DeviceKind;
use serde::{Deserialize, Serialize};

use crate::access::device_admin::{Outcome, switch_as};
use crate::access::device_cache::{cached_devices, forget_devices};
use crate::access::device_capability::{Capabilities, Capability};
use crate::access::device_meta::{DeviceMeta, apply, meta_path, read_meta, split};
use crate::access::device_pairing::PendingPairing;
use crate::access::device_record::Device;
use crate::access::device_token::{device_id_of, device_name, hash_matches, new_device_token};
use crate::access::private_file::{
    PrivateLock, lock_private, lock_private_shared, read_private_json, write_private_json,
};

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
    shared_devices(data_dir).map(|devices| devices.as_ref().clone())
}

fn shared_devices(data_dir: &Path) -> Result<Arc<Vec<Device>>, String> {
    cached_devices(data_dir, &devices_path(data_dir), || {
        load(data_dir).map(|(file, _)| file.devices)
    })
}

/* device changes wait until this drops */
pub fn hold_devices(data_dir: &Path) -> Result<PrivateLock, String> {
    lock_private_shared(&devices_path(data_dir))
}

/* devices.json read first; written last, meta never older */
fn load(data_dir: &Path) -> Result<(DeviceFile, DeviceMeta), String> {
    let mut file: DeviceFile = read_private_json(&devices_path(data_dir))?.unwrap_or_default();
    let meta = read_meta(data_dir)?;

    apply(&mut file, &meta);

    Ok((file, meta))
}

/* None actor is host (token file, local command) */
pub(in crate::access) fn actor_may_change(file: &DeviceFile, actor: Option<&str>) -> bool {
    actor.is_none_or(|id| file.devices.iter().any(|d| d.device_id == id && d.owner))
}

/* false if unknown; host may remove last owner */
#[cfg(test)]
pub fn revoke_device(data_dir: &Path, device_id: &str) -> Result<bool, String> {
    crate::access::device_admin::revoke_as(data_dir, None, device_id, true)
        .map(|outcome| outcome == Outcome::Done)
}

/* false when no device has that id */
pub fn set_device_capability(
    data_dir: &Path,
    device_id: &str,
    capability: Capability,
    enabled: bool,
) -> Result<bool, String> {
    switch_as(data_dir, None, device_id, capability, enabled)
        .map(|outcome| outcome == Outcome::Done)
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

    Ok(shared_devices(data_dir)?
        .iter()
        .find(|device| device.device_id == device_id && hash_matches(&device.token_sha256, token))
        .map(|device| DeviceState {
            device_id: device.device_id.clone(),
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
    change_if(data_dir, |file| edit(file).map(|value| (value, true)))
}

/* edit reports change; a no-op writes nothing */
pub(in crate::access) fn change_if<T>(
    data_dir: &Path,
    edit: impl FnOnce(&mut DeviceFile) -> Result<(T, bool), String>,
) -> Result<T, String> {
    if !data_dir.is_dir() {
        return Err(format!(
            "{} does not exist; start markhor serve once",
            data_dir.display()
        ));
    }

    let path = devices_path(data_dir);
    let _lock = lock_private(&path)?;
    let (mut file, old) = load(data_dir)?;
    let (value, changed) = edit(&mut file)?;

    if changed {
        let saved = save(data_dir, &file, &old);

        forget_devices(data_dir);
        saved?;
    }

    Ok(value)
}

/* meta first, so a crash never loosens roles */
fn save(data_dir: &Path, file: &DeviceFile, old: &DeviceMeta) -> Result<(), String> {
    let (meta, had_stale) = split(file).keeping_stale(old);

    write_private_json(&meta_path(data_dir), &meta)?;
    write_private_json(&devices_path(data_dir), file)?;

    if had_stale && let Err(error) = write_private_json(&meta_path(data_dir), &split(file)) {
        tracing::warn!(%error, "cannot prune device-meta.json");
    }

    Ok(())
}

fn devices_path(data_dir: &Path) -> PathBuf {
    data_dir.join(DEVICES_FILE)
}

#[cfg(test)]
#[path = "device-store-tests.rs"]
mod tests;
