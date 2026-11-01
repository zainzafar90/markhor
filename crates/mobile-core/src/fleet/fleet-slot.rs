use serde::{Deserialize, Serialize};

use crate::cache::cache_file::{read_json, write_json};
use crate::ffi::ffi_error::CoreError;

pub const PRIMARY: &str = "primary";
const FOLDER: &str = "servers";
const RECORD: &str = "server.json";

/* no secrets; labels survive being offline */
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct SlotRecord {
    pub environment_id: Option<String>,
    pub name: Option<String>,
    pub origin: Option<String>,
}

pub fn slot_dir(core_dir: &str, slot: &str) -> String {
    if slot == PRIMARY {
        return core_dir.to_owned();
    }

    format!("{core_dir}/{FOLDER}/{slot}")
}

pub fn list_slots(core_dir: &str) -> Vec<String> {
    let mut found: Vec<String> = std::fs::read_dir(format!("{core_dir}/{FOLDER}"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|entry| entry.path().is_dir())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .filter(|name| uuid::Uuid::parse_str(name).is_ok())
        .collect();

    found.sort();
    found.insert(0, PRIMARY.to_owned());

    found
}

pub fn read_record(dir: &str) -> SlotRecord {
    match read_json(dir, RECORD) {
        Ok(record) => record.unwrap_or_default(),
        Err(error) => {
            tracing::warn!(class = error.class(), "could not read a server record");

            SlotRecord::default()
        }
    }
}

pub fn write_record(dir: &str, record: &SlotRecord) -> Result<(), CoreError> {
    write_json(dir, RECORD, record)
}
