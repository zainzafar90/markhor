use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use zenro_contract::block::ConversationSummary;

use crate::ffi::ffi_error::CoreError;

const FILE: &str = "inbox-cache.json";

/* the last list read from one server; nothing in it is a secret */
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub origin: String,
    pub chats: Vec<ConversationSummary>,
    /* project id to name */
    pub projects: HashMap<String, String>,
}

fn path_of(dir: &str) -> PathBuf {
    Path::new(dir).join(FILE)
}

fn storage(error: &std::io::Error) -> CoreError {
    CoreError::Storage {
        transient: true,
        reason: format!("cache: {}", error.kind()),
    }
}

/* the snapshot for this server; a foreign or unreadable one is deleted */
pub fn load(dir: &str, origin: &str) -> Result<Option<Snapshot>, CoreError> {
    let path = path_of(dir);
    let text = match std::fs::read_to_string(&path) {
        Ok(text) => text,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(error) => return Err(storage(&error)),
    };

    match serde_json::from_str::<Snapshot>(&text) {
        Ok(snapshot) if snapshot.origin == origin => Ok(Some(snapshot)),
        _ => {
            clear(dir)?;

            Ok(None)
        }
    }
}

/* write beside, then rename: a kill leaves the old file whole */
pub fn save(dir: &str, snapshot: &Snapshot) -> Result<(), CoreError> {
    let path = path_of(dir);
    let temp = path.with_extension("tmp");
    let text = serde_json::to_string(snapshot)
        .map_err(|_| CoreError::internal("the cache could not be encoded"))?;

    std::fs::create_dir_all(dir).map_err(|error| storage(&error))?;
    std::fs::write(&temp, text).map_err(|error| storage(&error))?;
    std::fs::rename(&temp, &path).map_err(|error| storage(&error))
}

pub fn clear(dir: &str) -> Result<(), CoreError> {
    match std::fs::remove_file(path_of(dir)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(error) => Err(storage(&error)),
    }
}

#[cfg(test)]
#[path = "cache-snapshot-tests.rs"]
mod tests;
