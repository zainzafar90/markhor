use serde::{Deserialize, Serialize};

use crate::cache::cache_file::{read_json, remove, write_json};
use crate::ffi::ffi_error::CoreError;

pub const FILE: &str = "inbox-cache.left.json";

#[derive(Serialize, Deserialize)]
struct Left {
    origin: String,
    at_ms: i64,
}

/* survives the process being killed while away */
pub fn save(dir: &str, origin: &str, at_ms: i64) -> Result<(), CoreError> {
    let left = Left {
        origin: origin.to_owned(),
        at_ms,
    };

    write_json(dir, FILE, &left)
}

/* read once: the file goes either way */
pub fn take(dir: &str, origin: &str) -> Result<Option<i64>, CoreError> {
    let left = read_json::<Left>(dir, FILE);

    remove(dir, FILE)?;

    Ok(left?
        .filter(|each| each.origin == origin)
        .map(|each| each.at_ms))
}

#[cfg(test)]
#[path = "cache-away-tests.rs"]
mod tests;
