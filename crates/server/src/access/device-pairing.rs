use std::path::Path;

use markhor_contract::device::DeviceKind;
use serde::{Deserialize, Serialize};

use crate::access::device_store::{DeviceFile, Minted, actor_may_change, add_device, change};
use crate::access::device_token::{device_name, hash_matches, new_pairing_code, sha256_hex};

pub const PAIRING_TTL_SECS: u64 = 10 * 60;

/* a one-use code waiting for its device */
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::access) struct PendingPairing {
    pub(in crate::access) code_sha256: String,
    name: String,
    expires_at_unix: u64,
    /* kept in device-meta.json; a machine-made link is an owner's */
    #[serde(skip, default = "machine_made")]
    pub(in crate::access) owner: bool,
}

fn machine_made() -> bool {
    true
}

/* returns the one-use code for the pairing link */
pub fn start_pairing(data_dir: &Path, name: &str, now: u64, owner: bool) -> Result<String, String> {
    let name = device_name(name)?;
    let code = new_pairing_code()?;
    let code_sha256 = sha256_hex(&code);

    change(data_dir, |file| {
        add_pending(file, code_sha256, name, now, owner);

        Ok(code)
    })
}

fn add_pending(file: &mut DeviceFile, code_sha256: String, name: String, now: u64, owner: bool) {
    file.pairings
        .retain(|pairing| pairing.expires_at_unix > now);
    file.pairings.push(PendingPairing {
        code_sha256,
        name,
        expires_at_unix: now + PAIRING_TTL_SECS,
        owner,
    });
}

/* None: the asking device is no longer an owner */
pub fn start_pairing_as(
    data_dir: &Path,
    actor: Option<&str>,
    name: &str,
    now: u64,
) -> Result<Option<String>, String> {
    let name = device_name(name)?;
    let code = new_pairing_code()?;
    let code_sha256 = sha256_hex(&code);

    change(data_dir, |file| {
        if !actor_may_change(file, actor) {
            return Ok(None);
        }

        add_pending(file, code_sha256, name, now, false);

        Ok(Some(code))
    })
}

/* None: unknown, used or expired code */
pub fn claim_pairing(
    data_dir: &Path,
    code: &str,
    now: u64,
    kind: Option<DeviceKind>,
) -> Result<Option<Minted>, String> {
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

        add_device(file, pairing.name, now, pairing.owner, kind).map(Some)
    })
}
