use std::sync::atomic::Ordering;

use crate::cache::cache_file::{read_json, remove, write_json};
use crate::chat::chat_wipe::retry_once;
use crate::ffi::ffi_error::CoreError;
use crate::session::session_core::Session;

const FILE: &str = "wipe-owed.json";

impl Session {
    /* a wipe that failed is kept on disk, so a restart cannot revive the pairing */
    pub(crate) fn owe_wipe(&self) {
        self.wipe_owed.store(true, Ordering::SeqCst);

        let dir = &self.options.cache_dir;

        if dir.is_empty() {
            return;
        }

        if let Err(error) = write_json(dir, FILE, &true) {
            tracing::warn!(class = error.class(), "could not record the owed wipe");
        }
    }

    pub fn wipe_owed(&self) -> bool {
        let dir = &self.options.cache_dir;

        self.wipe_owed.load(Ordering::SeqCst)
            || (!dir.is_empty() && read_json::<bool>(dir, FILE).ok().flatten().is_some())
    }

    fn pay_wipe(&self) -> Result<(), CoreError> {
        self.wipe_owed.store(false, Ordering::SeqCst);

        let dir = &self.options.cache_dir;

        if dir.is_empty() {
            return Ok(());
        }

        remove(dir, FILE)
    }

    /* the outcome of a full wipe: done, or owed until it works */
    pub(crate) fn wiped(&self, ok: bool) {
        if !ok {
            self.owe_wipe();

            return;
        }

        if let Err(error) = self.pay_wipe() {
            tracing::warn!(class = error.class(), "could not clear the owed wipe");
        }
    }

    /* the error reaches whoever tries next: resume or a new pairing */
    pub(crate) fn settle_owed_wipe(&self) -> Result<(), CoreError> {
        if !self.wipe_owed() {
            return Ok(());
        }

        let epoch = self.lock().epoch;

        retry_once("owed", || {
            self.wipe_user_data()?;
            self.wipe_storage(epoch)
        })?;

        self.pay_wipe()
    }
}

#[cfg(test)]
#[path = "session-wipe-owed-tests.rs"]
mod tests;
