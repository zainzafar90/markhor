use std::sync::Arc;

use crate::chat::chat_demo_ops::{demo_remove_queued, demo_send, demo_send_now, demo_stop};
use crate::chat::chat_demo_resolve::demo_resolve;
use crate::chat::chat_handle::{ChatHandle, unavailable};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::AttachmentView;
use crate::ffi::ffi_records_composer::{SendMode, SendReceipt, SendResolution};

#[uniffi::export]
impl ChatHandle {
    /* true: an unreadable file moved aside, sending resumes */
    pub fn set_aside_saved_messages(&self) -> Result<bool, CoreError> {
        self.ctx.session.set_aside_saved_sends()
    }

    /* expected_run_id mismatch is RunChanged */
    pub async fn send(
        &self,
        text: String,
        attachment_ids: Vec<String>,
        mode: SendMode,
        expected_run_id: Option<String>,
    ) -> Result<SendReceipt, CoreError> {
        let ctx = Arc::clone(&self.ctx);
        let summary = ctx.summary().ok_or_else(unavailable)?;
        let facts = self.facts(&summary);

        self.run(async move {
            if ctx.session.demo {
                return demo_send(&ctx, &facts, &text, attachment_ids, mode, expected_run_id);
            }

            ctx.send_real(&facts, text, attachment_ids, mode, expected_run_id)
                .await
        })
        .await
    }

    /* the next message goes out without idle compaction */
    pub fn skip_idle_compaction_once(&self) {
        self.ctx.session.skip_idle_compaction_once(&self.ctx.id);
    }

    /* Retry, MarkDone or Cancel, as the state allows */
    pub async fn resolve_send(
        &self,
        command_id: String,
        action: SendResolution,
    ) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_resolve(&ctx, &command_id, action).map(|_| ());
            }

            ctx.resolve_real(&command_id, action).await.map(|_| ())
        })
        .await
    }

    /* same as resolve_send with Retry */
    pub async fn retry_send(&self, command_id: String) -> Result<SendReceipt, CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            let used = if ctx.session.demo {
                demo_resolve(&ctx, &command_id, SendResolution::Retry)?
            } else {
                ctx.resolve_real(&command_id, SendResolution::Retry).await?
            };

            Ok(SendReceipt {
                command_id: used,
                mode: SendMode::Queue,
            })
        })
        .await
    }

    /* refused send files, staged again for edit */
    pub fn held_files(
        &self,
        command_id: String,
        text: String,
    ) -> Result<Vec<AttachmentView>, CoreError> {
        self.ctx.take_held_files(&command_id, &text)
    }

    /* files kept with the draft across a relaunch */
    pub fn draft_files(&self) -> Vec<AttachmentView> {
        self.ctx.draft_files()
    }

    pub fn remove_queued(&self, command_id: String) -> Result<(), CoreError> {
        if self.ctx.session.demo {
            return demo_remove_queued(&self.ctx, &command_id);
        }

        self.ctx.remove_queued_real(&command_id)
    }

    pub async fn send_queued_now(
        &self,
        command_id: String,
        expected_run_id: Option<String>,
    ) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);
        let summary = ctx.summary().ok_or_else(unavailable)?;
        let facts = self.facts(&summary);

        self.run(async move {
            if ctx.session.demo {
                return demo_send_now(&ctx, &facts, &command_id, expected_run_id);
            }

            ctx.send_now_real(&facts, &command_id, expected_run_id)
                .await
        })
        .await
    }

    pub async fn stop(&self, expected_run_id: String) -> Result<(), CoreError> {
        let ctx = Arc::clone(&self.ctx);

        self.run(async move {
            if ctx.session.demo {
                return demo_stop(&ctx, &expected_run_id);
            }

            ctx.stop_real(&expected_run_id).await
        })
        .await
    }
}
