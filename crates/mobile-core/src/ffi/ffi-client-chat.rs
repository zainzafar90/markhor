use std::sync::Arc;

use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_open::open_with_ticket;
use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;

#[uniffi::export]
impl MarkhorClient {
    pub fn open_chat(
        &self,
        conversation_id: String,
        ticket: Option<String>,
    ) -> Result<Arc<ChatHandle>, CoreError> {
        let ctx = open_with_ticket(self.session.clone(), &conversation_id, ticket.as_deref())?;

        Ok(Arc::new(ChatHandle { ctx }))
    }
}
