use crate::cache::cache_drafts_inner::{Announce, FILE, Inner, Map};
use std::sync::{Arc, Condvar, Mutex};

use crate::cache::cache_file::remove;
use crate::cache::cache_outbox::StoredFile;
use crate::ffi::ffi_error::CoreError;

pub const MAX_DRAFT_BYTES: usize = 64 * 1024;

fn files_key(chat: &str) -> String {
    format!("{chat}#files")
}

fn read_files(map: &Map, chat: &str) -> Vec<StoredFile> {
    match map
        .get(&files_key(chat))
        .map(|json| serde_json::from_str(json))
    {
        Some(Ok(files)) => files,
        Some(Err(error)) => {
            tracing::warn!(%error, "unreadable draft files");

            Vec::new()
        }
        None => Vec::new(),
    }
}

fn write_files(map: &mut Map, chat: &str, files: &[StoredFile]) -> Result<(), CoreError> {
    let kept = serde_json::to_string(files)
        .map_err(|error| CoreError::internal(format!("draft files: {error}")))?;

    map.insert(files_key(chat), kept);

    Ok(())
}

/* writes coalesce in the background or at flush */
pub struct DraftStore {
    inner: Arc<Inner>,
}

impl DraftStore {
    pub fn new(dir: String) -> Self {
        let inner = Arc::new(Inner {
            dir,
            state: Mutex::default(),
            wake: Condvar::new(),
            announce: Mutex::default(),
        });

        if !inner.dir.is_empty() {
            let worker = Arc::clone(&inner);

            if std::thread::Builder::new()
                .name("markhor-drafts".to_owned())
                .spawn(move || worker.run())
                .is_err()
            {
                tracing::warn!("could not start the drafts writer");
            }
        }

        Self { inner }
    }

    /* runs on writer thread on failure or recovery */
    pub fn on_problem_change(&self, told: Announce) {
        *self
            .inner
            .announce
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner) = Some(told);
    }

    pub fn generation(&self) -> u64 {
        self.inner.state().generation
    }

    pub fn problem(&self) -> Option<String> {
        let mut state = self.inner.state();

        self.inner.loaded(&mut state);

        state.problem.clone().or_else(|| state.unsaved.clone())
    }

    pub fn get(&self, chat: &str) -> String {
        let mut state = self.inner.state();

        self.inner
            .loaded(&mut state)
            .get(chat)
            .cloned()
            .unwrap_or_default()
    }

    /* empty draft deletes its entry; generation fences handles */
    pub fn set(&self, chat: &str, text: &str, generation: u64) -> Result<(), CoreError> {
        self.change(chat, text, generation, |_| Ok(()))
    }

    /* text lands with refs merged into the saved ones */
    pub fn set_with_files(
        &self,
        chat: &str,
        text: &str,
        files: &[StoredFile],
        generation: u64,
    ) -> Result<(), CoreError> {
        self.change(chat, text, generation, |map| {
            let mut all = read_files(map, chat);

            for file in files {
                if !all
                    .iter()
                    .any(|kept| kept.attachment_id == file.attachment_id)
                {
                    all.push(file.clone());
                }
            }

            write_files(map, chat, &all)
        })
    }

    /* drops one ref under the lock, text untouched */
    pub fn remove_file(
        &self,
        chat: &str,
        attachment_id: &str,
        generation: u64,
    ) -> Result<(), CoreError> {
        let mut state = self.inner.state();

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        let map = self.inner.loaded(&mut state);
        let mut all = read_files(map, chat);
        let before = all.len();

        all.retain(|file| file.attachment_id != attachment_id);

        if all.len() == before {
            return Ok(());
        }

        write_files(map, chat, &all)?;
        state.dirty = true;
        self.inner.wake.notify_one();

        Ok(())
    }

    /* unreadable refs read as none */
    pub fn files(&self, chat: &str) -> Vec<StoredFile> {
        let mut state = self.inner.state();

        read_files(self.inner.loaded(&mut state), chat)
    }

    pub fn clear_files(&self, chat: &str, generation: u64) -> Result<(), CoreError> {
        let mut state = self.inner.state();

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        if self
            .inner
            .loaded(&mut state)
            .remove(&files_key(chat))
            .is_some()
        {
            state.dirty = true;
            self.inner.wake.notify_one();
        }

        Ok(())
    }

    fn change(
        &self,
        chat: &str,
        text: &str,
        generation: u64,
        extra: impl FnOnce(&mut Map) -> Result<(), CoreError>,
    ) -> Result<(), CoreError> {
        if text.len() > MAX_DRAFT_BYTES {
            return Err(CoreError::invalid("the draft is too long"));
        }

        let mut state = self.inner.state();

        if state.generation != generation {
            return Err(CoreError::Unpaired);
        }

        self.inner.loaded(&mut state);

        if state.problem.is_some() {
            return Err(CoreError::Storage {
                transient: false,
                reason: "the saved drafts are unreadable and were kept".to_owned(),
            });
        }

        let map = self.inner.loaded(&mut state);

        if text.is_empty() {
            map.remove(chat);
        } else {
            map.insert(chat.to_owned(), text.to_owned());
        }

        extra(map)?;
        state.dirty = true;
        self.inner.wake.notify_one();

        Ok(())
    }

    /* suspend: nothing waits in memory */
    pub fn flush(&self) -> Result<(), CoreError> {
        let mut state = self.inner.state();

        self.inner.write_now(&mut state)
    }

    /* unpair or 401: old drafts go, handles fenced */
    pub fn wipe(&self) -> Result<(), CoreError> {
        let mut state = self.inner.state();

        state.generation += 1;
        state.map = Some(Map::new());
        state.dirty = false;
        state.problem = None;

        if state.unsaved.take().is_some() {
            self.inner.announce();
        }

        if self.inner.dir.is_empty() {
            return Ok(());
        }

        remove(&self.inner.dir, FILE)
    }
}

impl Drop for DraftStore {
    fn drop(&mut self) {
        self.inner.state().closed = true;
        self.inner.wake.notify_all();
    }
}

#[cfg(test)]
#[path = "cache-drafts-tests.rs"]
mod tests;
