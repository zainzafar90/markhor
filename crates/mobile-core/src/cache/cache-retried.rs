use std::collections::HashSet;
use std::sync::{Mutex, PoisonError};

use serde::{Deserialize, Serialize};

use crate::cache::cache_file::{read_json, write_json};
use crate::ffi::ffi_error::CoreError;

pub const FILE: &str = "retried-sends.json";
const CAP: usize = 200;

#[derive(Serialize, Deserialize)]
struct Retried {
    pairing_id: String,
    ids: Vec<String>,
}

/* failed sends the server already sent again */
pub struct RetriedStore {
    dir: String,
    lock: Mutex<()>,
}

impl RetriedStore {
    pub fn new(dir: String) -> Self {
        Self {
            dir,
            lock: Mutex::new(()),
        }
    }

    pub fn load(&self, pairing_id: &str) -> Result<HashSet<String>, CoreError> {
        if self.dir.is_empty() {
            return Ok(HashSet::new());
        }

        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);

        Ok(self.read(pairing_id)?.into_iter().collect())
    }

    /* oldest ids fall off past the cap */
    pub fn add(&self, pairing_id: &str, id: &str) -> Result<(), CoreError> {
        if self.dir.is_empty() {
            return Ok(());
        }

        let _guard = self.lock.lock().unwrap_or_else(PoisonError::into_inner);
        let mut ids = self.read(pairing_id)?;

        if ids.iter().any(|each| each == id) {
            return Ok(());
        }

        ids.push(id.to_owned());
        ids.drain(..ids.len().saturating_sub(CAP));

        let saved = Retried {
            pairing_id: pairing_id.to_owned(),
            ids,
        };

        write_json(&self.dir, FILE, &saved)
    }

    fn read(&self, pairing_id: &str) -> Result<Vec<String>, CoreError> {
        Ok(read_json::<Retried>(&self.dir, FILE)?
            .filter(|saved| saved.pairing_id == pairing_id)
            .map(|saved| saved.ids)
            .unwrap_or_default())
    }
}

#[cfg(test)]
#[path = "cache-retried-tests.rs"]
mod tests;
