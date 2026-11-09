use std::sync::atomic::Ordering;

use crate::cache::cache_outbox::StoredFile;
use crate::chat::chat_ctx::ChatCtx;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::{AttachmentView, SendState};

impl ChatCtx {
    /* text and files are on disk before this returns */
    pub fn take_held_files(
        &self,
        command_id: &str,
        text: &str,
    ) -> Result<Vec<AttachmentView>, CoreError> {
        let files = self
            .lock()
            .live
            .pending
            .iter()
            .find(|each| {
                each.state == SendState::Rejected
                    && each.command.command_id.to_string() == command_id
            })
            .map(|each| each.files.clone())
            .ok_or(CoreError::NotPending)?;

        self.fence()?;
        self.session.drafts.set_with_files(
            &self.id,
            text,
            &files,
            self.draft_gen.load(Ordering::SeqCst),
        )?;
        self.session.drafts.flush()?;

        Ok(self.restage(files))
    }

    /* files saved with the draft, staged again */
    pub fn draft_files(&self) -> Vec<AttachmentView> {
        match self.fence() {
            Ok(()) => self.restage(self.session.drafts.files(&self.id)),
            Err(_) => Vec::new(),
        }
    }

    fn restage(&self, files: Vec<StoredFile>) -> Vec<AttachmentView> {
        let mut state = self.lock();

        for file in &files {
            state
                .live
                .staged
                .insert(file.attachment_id.clone(), file.clone());
        }

        files
            .into_iter()
            .map(|file| AttachmentView {
                attachment_id: file.attachment_id,
                name: file.name,
                mime: file.mime,
                is_image: file.is_image,
                size: file.size,
            })
            .collect()
    }

    /* a queued send now owns the files */
    pub fn forget_draft_files(&self) {
        let generation = self.draft_gen.load(Ordering::SeqCst);

        if let Err(error) = self.session.drafts.clear_files(&self.id, generation) {
            tracing::warn!(class = error.class(), "could not clear draft files");
        }
    }

    /* a removed file must not return after relaunch */
    pub fn drop_draft_file(&self, attachment_id: &str) {
        let kept = self.session.drafts.files(&self.id);
        let rest: Vec<StoredFile> = kept
            .iter()
            .filter(|file| file.attachment_id != attachment_id)
            .cloned()
            .collect();

        if rest.len() == kept.len() {
            return;
        }

        let text = self.session.drafts.get(&self.id);
        let generation = self.draft_gen.load(Ordering::SeqCst);

        if let Err(error) = self
            .session
            .drafts
            .set_with_files(&self.id, &text, &rest, generation)
        {
            tracing::warn!(class = error.class(), "could not update draft files");
        }
    }
}
