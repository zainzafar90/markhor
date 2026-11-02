use std::collections::HashMap;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use markhor_contract::block::ConversationSummary;
use serde::{Deserialize, Serialize};

use crate::ffi::ffi_error::CoreError;

const FILE: &str = "inbox-cache.json";

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Snapshot {
    pub origin: String,
    pub chats: Vec<ConversationSummary>,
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

pub fn save(dir: &str, snapshot: &Snapshot, temp_name: &str) -> Result<(), CoreError> {
    let path = path_of(dir);
    let temp = Path::new(dir).join(temp_name);
    let text = serde_json::to_string(snapshot)
        .map_err(|_| CoreError::internal("the cache could not be encoded"))?;

    std::fs::create_dir_all(dir).map_err(|error| storage(&error))?;
    std::fs::write(&temp, text).map_err(|error| storage(&error))?;
    std::fs::rename(&temp, &path).map_err(|error| {
        let _ = std::fs::remove_file(&temp);

        storage(&error)
    })
}

/* interrupted-write temp files go with the cache */
pub fn clear(dir: &str) -> Result<(), CoreError> {
    match std::fs::remove_file(path_of(dir)) {
        Ok(()) => {}
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(error) => return Err(storage(&error)),
    }

    for file in [
        crate::cache::cache_alerts::FILE,
        crate::cache::cache_away::FILE,
        crate::cache::cache_away_window::FILE,
        crate::cache::cache_models::FILE,
        crate::cache::cache_models::FETCHED,
    ] {
        crate::cache::cache_file::remove(dir, file)?;
    }

    let Ok(entries) = std::fs::read_dir(dir) else {
        return Ok(());
    };

    for entry in entries.flatten() {
        let name = entry.file_name();
        let name = name.to_string_lossy();

        if name.starts_with("inbox-cache.") && name.ends_with(".tmp") {
            std::fs::remove_file(entry.path()).map_err(|error| storage(&error))?;
        }
    }

    Ok(())
}

#[cfg(test)]
#[path = "cache-snapshot-tests.rs"]
mod tests;
