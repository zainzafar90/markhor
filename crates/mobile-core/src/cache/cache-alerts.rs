use std::collections::HashSet;

use serde::{Deserialize, Serialize};

use crate::cache::cache_file::{read_json, write_json};
use crate::ffi::ffi_error::CoreError;

pub const FILE: &str = "inbox-cache.alerts.json";

#[derive(Serialize, Deserialize)]
struct Seen {
    origin: String,
    keys: Vec<String>,
}

/* another server's keys are not ours */
pub fn load(dir: &str, origin: &str) -> Result<HashSet<String>, CoreError> {
    Ok(read_json::<Seen>(dir, FILE)?
        .filter(|seen| seen.origin == origin)
        .map(|seen| seen.keys.into_iter().collect())
        .unwrap_or_default())
}

pub fn save(dir: &str, origin: &str, keys: &HashSet<String>) -> Result<(), CoreError> {
    let seen = Seen {
        origin: origin.to_owned(),
        keys: keys.iter().cloned().collect(),
    };

    write_json(dir, FILE, &seen)
}

#[cfg(test)]
#[path = "cache-alerts-tests.rs"]
mod tests;
