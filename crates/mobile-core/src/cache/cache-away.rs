use markhor_contract::block::ConversationSummary;
use serde::{Deserialize, Serialize};

use crate::cache::cache_file::{read_json, remove, write_json};
use crate::ffi::ffi_error::CoreError;

pub const FILE: &str = "inbox-cache.left.json";

#[derive(Serialize, Deserialize)]
struct Left {
    pairing_id: String,
    at_ms: i64,
    chats: Vec<ConversationSummary>,
}

/* departure time and the chats as they were; survives the process being killed */
pub fn save(
    dir: &str,
    pairing_id: &str,
    at_ms: i64,
    chats: &[ConversationSummary],
) -> Result<(), CoreError> {
    let left = Left {
        pairing_id: pairing_id.to_owned(),
        at_ms,
        chats: chats.to_vec(),
    };

    write_json(dir, FILE, &left)
}

/* read once: the file goes either way */
pub fn take(
    dir: &str,
    pairing_id: &str,
) -> Result<Option<(i64, Vec<ConversationSummary>)>, CoreError> {
    let left = read_json::<Left>(dir, FILE);

    remove(dir, FILE)?;

    Ok(left?
        .filter(|each| each.pairing_id == pairing_id)
        .map(|each| (each.at_ms, each.chats)))
}

#[cfg(test)]
#[path = "cache-away-tests.rs"]
mod tests;
