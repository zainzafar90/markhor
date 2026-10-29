use std::collections::HashMap;
use std::path::Path;
use std::sync::{Mutex, PoisonError};

use crate::ffi::ffi_error::CoreError;

const FILE: &str = "drafts.json";
pub const MAX_DRAFT_BYTES: usize = 64 * 1024;

type Map = HashMap<String, String>;

pub struct DraftStore {
    dir: String,
    map: Mutex<Option<Map>>,
}

fn storage(error: &std::io::Error) -> CoreError {
    CoreError::Storage {
        transient: true,
        reason: format!("drafts: {}", error.kind()),
    }
}

/* a missing or corrupt file starts empty */
fn read(dir: &str) -> Map {
    std::fs::read_to_string(Path::new(dir).join(FILE))
        .ok()
        .and_then(|text| serde_json::from_str(&text).ok())
        .unwrap_or_default()
}

fn write(dir: &str, map: &Map) -> Result<(), CoreError> {
    let text = serde_json::to_string(map)
        .map_err(|_| CoreError::internal("the drafts could not be encoded"))?;
    let temp = Path::new(dir).join("drafts.tmp");

    std::fs::create_dir_all(dir).map_err(|error| storage(&error))?;
    std::fs::write(&temp, text).map_err(|error| storage(&error))?;
    std::fs::rename(&temp, Path::new(dir).join(FILE)).map_err(|error| storage(&error))
}

impl DraftStore {
    pub fn new(dir: String) -> Self {
        Self {
            dir,
            map: Mutex::new(None),
        }
    }

    pub fn get(&self, chat: &str) -> String {
        let mut guard = self.map.lock().unwrap_or_else(PoisonError::into_inner);
        let map = guard.get_or_insert_with(|| read(&self.dir));

        map.get(chat).cloned().unwrap_or_default()
    }

    /* an empty draft deletes its entry */
    pub fn set(&self, chat: &str, text: &str) -> Result<(), CoreError> {
        if text.len() > MAX_DRAFT_BYTES {
            return Err(CoreError::invalid("the draft is too long"));
        }

        let mut guard = self.map.lock().unwrap_or_else(PoisonError::into_inner);
        let map = guard.get_or_insert_with(|| read(&self.dir));

        if text.is_empty() {
            map.remove(chat);
        } else {
            map.insert(chat.to_owned(), text.to_owned());
        }

        if self.dir.is_empty() {
            return Ok(());
        }

        write(&self.dir, map)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_draft_survives_a_new_store_on_the_same_dir() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().to_str().unwrap().to_owned();

        DraftStore::new(path.clone())
            .set("c1", "half a thought")
            .unwrap();

        assert_eq!(DraftStore::new(path).get("c1"), "half a thought");
    }

    #[test]
    fn clearing_removes_and_memory_only_stores_work() {
        let store = DraftStore::new(String::new());

        store.set("c1", "x").unwrap();
        assert_eq!(store.get("c1"), "x");
        store.set("c1", "").unwrap();
        assert_eq!(store.get("c1"), "");
        assert!(store.set("c1", &"y".repeat(MAX_DRAFT_BYTES + 1)).is_err());
    }
}
