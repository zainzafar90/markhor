use crate::chat::chat_ctx::ChatCtx;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::{AttachmentView, SendState};

impl ChatCtx {
    /* a refused send's files go back to staged */
    pub fn take_held_files(&self, command_id: &str) -> Result<Vec<AttachmentView>, CoreError> {
        let mut state = self.lock();
        let files = state
            .live
            .pending
            .iter()
            .find(|each| {
                each.state == SendState::Rejected
                    && each.command.command_id.to_string() == command_id
            })
            .map(|each| each.files.clone())
            .ok_or(CoreError::NotPending)?;

        for file in &files {
            state
                .live
                .staged
                .insert(file.attachment_id.clone(), file.clone());
        }

        Ok(files
            .into_iter()
            .map(|file| AttachmentView {
                attachment_id: file.attachment_id,
                name: file.name,
                mime: file.mime,
                is_image: file.is_image,
                size: file.size,
            })
            .collect())
    }
}
