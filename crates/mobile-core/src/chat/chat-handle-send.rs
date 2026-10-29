use std::sync::Arc;

use crate::chat::chat_demo_misc::demo_upload;
use crate::chat::chat_demo_ops::{demo_remove_queued, demo_send, demo_send_now, demo_stop};
use crate::chat::chat_handle::{ChatHandle, unavailable};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::{SendMode, SendReceipt};

#[uniffi::export]
impl ChatHandle {
    pub async fn send(
        &self,
        text: String,
        attachment_ids: Vec<String>,
        mode: SendMode,
    ) -> Result<SendReceipt, CoreError> {
        let ctx = Arc::clone(&self.ctx);
        let summary = ctx.summary().ok_or_else(unavailable)?;
        let facts = self.facts(&summary);

        self.run(async move {
            if ctx.session.demo {
                return demo_send(&ctx, &facts, &text, attachment_ids, mode);
            }

            Err(unavailable())
        })
        .await
    }

    /* a failed send goes again with its original command id */
    pub async fn retry_send(&self, command_id: String) -> Result<SendReceipt, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            let _ = (&ctx, &command_id);

            Err(unavailable())
        })
        .await
    }

    pub fn remove_queued(&self, command_id: String) -> Result<(), CoreError> {
        if self.ctx.session.demo {
            return demo_remove_queued(&self.ctx, &command_id);
        }

        Err(unavailable())
    }

    pub async fn send_queued_now(&self, command_id: String) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_send_now(&ctx, &command_id);
            }

            Err(unavailable())
        })
        .await
    }

    pub async fn stop(&self) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_stop(&ctx);
            }

            Err(unavailable())
        })
        .await
    }

    pub async fn upload_attachment_bytes(
        &self,
        bytes: Vec<u8>,
        name: String,
        mime: String,
    ) -> Result<String, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_upload(bytes.len() as u64, &name, &mime);
            }

            Err(unavailable())
        })
        .await
    }

    pub async fn upload_attachment_file(
        &self,
        file_path: String,
        name: String,
        mime: String,
    ) -> Result<String, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if !ctx.session.demo {
                return Err(unavailable());
            }

            let size = std::fs::metadata(&file_path)
                .map_err(|_| CoreError::invalid("the file could not be read"))?
                .len();

            demo_upload(size, &name, &mime)
        })
        .await
    }

    pub async fn remove_attachment(&self, attachment_id: String) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            let _ = &attachment_id;

            if ctx.session.demo {
                return Ok(());
            }

            Err(unavailable())
        })
        .await
    }

    pub async fn attachment_bytes(
        &self,
        attachment_id: String,
        thumbnail: bool,
    ) -> Result<Vec<u8>, CoreError> {
        let _ = (&attachment_id, thumbnail);

        Err(CoreError::invalid("attachment bytes are not available yet"))
    }
}
