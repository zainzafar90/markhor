use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::cache::cache_file::{read_json, write_json};
use crate::ffi::ffi_error::CoreError;

pub const FILE: &str = "inbox-cache.alerts.json";

#[derive(Serialize, Deserialize)]
struct Seen {
    pairing_id: String,
    keys: Vec<String>,
}

/* none: no baseline yet, which is not the same as an empty one */
pub fn load(dir: &str, pairing_id: &str) -> Result<Option<HashSet<String>>, CoreError> {
    Ok(read_json::<Seen>(dir, FILE)?
        .filter(|seen| seen.pairing_id == pairing_id)
        .map(|seen| seen.keys.into_iter().collect()))
}

pub fn save(dir: &str, pairing_id: &str, keys: &HashSet<String>) -> Result<(), CoreError> {
    let seen = Seen {
        pairing_id: pairing_id.to_owned(),
        keys: keys.iter().cloned().collect(),
    };

    write_json(dir, FILE, &seen)
}

#[cfg(test)]
#[path = "cache-alerts-tests.rs"]
mod tests;
