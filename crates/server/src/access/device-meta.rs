use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use markhor_contract::device::DeviceKind;
use serde::{Deserialize, Serialize};

use crate::access::device_capability::Capability;
use crate::access::device_store::DeviceFile;
use crate::access::private_file::read_private_json;

const META_FILE: &str = "device-meta.json";

/* what the previous release would refuse in devices.json */
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::access) struct DeviceMeta {
    #[serde(default)]
    devices: BTreeMap<String, DeviceExtra>,
    /* hashes of pending links from non-owner pairing */
    #[serde(default)]
    guest_pairings: BTreeSet<String>,
    /* hashes of links that turn the terminal on */
    #[serde(default)]
    terminal_pairings: BTreeSet<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct DeviceExtra {
    owner: bool,
    /* absent: device predates the switch, keeps preview */
    #[serde(default = "preview_on")]
    preview: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    last_seen_unix: Option<u64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<DeviceKind>,
}

fn preview_on() -> bool {
    true
}

pub(in crate::access) fn meta_path(data_dir: &Path) -> PathBuf {
    data_dir.join(META_FILE)
}

pub(in crate::access) fn read_meta(data_dir: &Path) -> Result<DeviceMeta, String> {
    Ok(read_private_json(&meta_path(data_dir))?.unwrap_or_default())
}

/* no entry keeps file's implication: owner unless hub */
pub(in crate::access) fn apply(file: &mut DeviceFile, meta: &DeviceMeta) {
    for device in &mut file.devices {
        if let Some(extra) = meta.devices.get(&device.device_id) {
            device.owner = extra.owner;
            device.capabilities.set(Capability::Preview, extra.preview);
            device.last_seen_unix = extra.last_seen_unix;
            device.kind = extra.kind;
        }
    }

    for pairing in &mut file.pairings {
        pairing.owner = !meta.guest_pairings.contains(&pairing.code_sha256);
        pairing.terminal = meta.terminal_pairings.contains(&pairing.code_sha256);
    }
}

pub(in crate::access) fn split(file: &DeviceFile) -> DeviceMeta {
    DeviceMeta {
        devices: file
            .devices
            .iter()
            .map(|device| {
                let extra = DeviceExtra {
                    owner: device.owner,
                    preview: device.capabilities.has(Capability::Preview),
                    last_seen_unix: device.last_seen_unix,
                    kind: device.kind,
                };

                (device.device_id.clone(), extra)
            })
            .collect(),
        guest_pairings: file
            .pairings
            .iter()
            .filter(|pairing| !pairing.owner)
            .map(|pairing| pairing.code_sha256.clone())
            .collect(),
        terminal_pairings: file
            .pairings
            .iter()
            .filter(|pairing| pairing.terminal)
            .map(|pairing| pairing.code_sha256.clone())
            .collect(),
    }
}

impl DeviceMeta {
    /* dropped entries stay until devices.json is written */
    pub(in crate::access) fn keeping_stale(mut self, old: &DeviceMeta) -> (Self, bool) {
        let before = (
            self.devices.len(),
            self.guest_pairings.len(),
            self.terminal_pairings.len(),
        );

        for (id, extra) in &old.devices {
            self.devices
                .entry(id.clone())
                .or_insert_with(|| extra.clone());
        }

        self.guest_pairings
            .extend(old.guest_pairings.iter().cloned());
        self.terminal_pairings
            .extend(old.terminal_pairings.iter().cloned());

        let grew = before
            != (
                self.devices.len(),
                self.guest_pairings.len(),
                self.terminal_pairings.len(),
            );

        (self, grew)
    }
}

#[cfg(test)]
#[path = "device-meta-tests.rs"]
mod tests;
