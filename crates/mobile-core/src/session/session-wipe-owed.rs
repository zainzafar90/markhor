use std::io::Write;
use std::path::Path;
use std::sync::atomic::Ordering;
use std::sync::{MutexGuard, PoisonError};

use crate::cache::cache_file::{read_json, remove};
use crate::chat::chat_wipe::retry_once;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;

const FILE: &str = "wipe-owed.json";

fn storage(error: &std::io::Error) -> CoreError {
    CoreError::Storage {
        transient: true,
        reason: format!("{FILE}: {}", error.kind()),
    }
}

/* the marker is on disk, directory entry included, before it is trusted */
fn write_durable(dir: &str) -> Result<(), CoreError> {
    std::fs::create_dir_all(dir).map_err(|error| storage(&error))?;

    let mut file = std::fs::File::create(Path::new(dir).join(FILE)).map_err(|e| storage(&e))?;

    file.write_all(b"true").map_err(|error| storage(&error))?;
    file.sync_all().map_err(|error| storage(&error))?;

    std::fs::File::open(dir)
        .and_then(|folder| folder.sync_all())
        .map_err(|error| storage(&error))
}

impl Session {
    /* unpair, 401 and claim all run inside this one lock */
    pub(crate) fn pairing_lock(&self) -> MutexGuard<'_, ()> {
        self.pairing_lock
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
    }

    /* a marker that cannot be read counts as owed */
    pub fn wipe_owed(&self) -> bool {
        let dir = &self.options.cache_dir;

        self.owed_in_memory.load(Ordering::SeqCst)
            || (!dir.is_empty() && !matches!(read_json::<bool>(dir, FILE), Ok(None)))
    }

    pub(crate) fn owe_wipe(&self) -> Result<(), CoreError> {
        match self.options.cache_dir.as_str() {
            "" => Ok(()),
            dir => write_durable(dir),
        }
    }

    /* the marker goes only after every wipe step worked */
    pub(crate) fn pay_wipe(&self) -> Result<(), CoreError> {
        let epoch = self.lock().epoch;

        retry_once("owed", || {
            self.wipe_user_data()?;
            self.wipe_storage(epoch)
        })?;

        let removed = match self.options.cache_dir.as_str() {
            "" => Ok(()),
            dir => remove(dir, FILE),
        };

        if removed.is_ok() {
            self.owed_in_memory.store(false, Ordering::SeqCst);
        }

        removed
    }

    /* the error reaches whoever tries next: resume or a new pairing */
    pub(crate) fn settle_owed_wipe(&self) -> Result<(), CoreError> {
        let _pairing = self.pairing_lock();

        if !self.wipe_owed() {
            return Ok(());
        }

        self.pay_wipe()
    }
}

#[cfg(test)]
#[path = "session-wipe-owed-tests.rs"]
mod tests;
