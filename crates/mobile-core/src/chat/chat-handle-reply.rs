use std::str::FromStr;
use std::sync::Arc;

use markhor_contract::ids::CommandId;
use uuid::Uuid;

use crate::chat::chat_composer::closing_of;
use crate::chat::chat_demo_ops::demo_send;
use crate::chat::chat_handle::{ChatHandle, unavailable};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::{SendMode, SendReceipt};
use crate::ffi::ffi_records_show::ClosingReply;

#[uniffi::export]
impl ChatHandle {
    /* one queued message under the id the web derives */
    pub async fn send_closing_reply(
        &self,
        block_id: String,
        index: u32,
    ) -> Result<SendReceipt, CoreError> {
        let ctx = Arc::clone(&self.ctx);
        let summary = ctx.summary().ok_or_else(unavailable)?;
        let facts = self.facts(&summary);

        self.run(async move {
            let closing = closing_of(&ctx.lock())
                .filter(|closing| closing.block_id == block_id)
                .ok_or_else(|| CoreError::invalid("that suggestion is no longer open"))?;
            let ClosingReply { text, command_id } = closing
                .replies
                .into_iter()
                .nth(index as usize)
                .ok_or_else(|| CoreError::invalid("that reply does not exist"))?;

            if ctx.session.demo {
                return demo_send(&ctx, &facts, &text, Vec::new(), SendMode::Queue, None);
            }

            let id = Uuid::from_str(&command_id)
                .map(CommandId)
                .map_err(|_| CoreError::internal("reply id"))?;

            ctx.send_with_id(&facts, text, Vec::new(), SendMode::Queue, None, id)
                .await
        })
        .await
    }
}
