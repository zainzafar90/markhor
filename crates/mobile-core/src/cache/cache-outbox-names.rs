use crate::cache::cache_outbox::{OutboxStore, StoredFile};
use crate::ffi::ffi_error::CoreError;

impl OutboxStore {
    /* files only; attempt and phase stay */
    pub fn set_files(&self, id: &str, files: Vec<StoredFile>) -> Result<bool, CoreError> {
        let mut state = self.lock();
        let mut next = self.items(&mut state)?.clone();
        let Some(found) = next.iter_mut().find(|each| each.id() == id) else {
            return Ok(false);
        };

        found.files = files;
        self.publish(&mut state, next)?;

        Ok(true)
    }
}
