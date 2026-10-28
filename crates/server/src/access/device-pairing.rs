use std::path::Path;

use serde::{Deserialize, Serialize};
use zenro_contract::device::DeviceKind;

use crate::access::device_store::{Minted, add_device, change};
use crate::access::device_token::{device_name, hash_matches, new_pairing_code, sha256_hex};

pub const PAIRING_TTL_SECS: u64 = 10 * 60;

/* a one-use code waiting for its device */
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(in crate::access) struct PendingPairing {
    code_sha256: String,
    name: String,
    expires_at_unix: u64,
    /* absent: made by zenro pair, on the machine */
    #[serde(default = "machine_made")]
    owner: bool,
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
        file.pairings
            .retain(|pairing| pairing.expires_at_unix > now);
        file.pairings.push(PendingPairing {
            code_sha256,
            name,
            expires_at_unix: now + PAIRING_TTL_SECS,
            owner,
        });

        Ok(code)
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
