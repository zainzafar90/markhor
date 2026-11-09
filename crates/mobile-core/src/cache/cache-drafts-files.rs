use super::DraftStore;
use crate::cache::cache_drafts_inner::Map;
use crate::cache::cache_outbox::StoredFile;
use crate::ffi::ffi_error::CoreError;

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

impl DraftStore {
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
}
