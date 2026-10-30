use std::sync::Arc;

use crate::chat::chat_handle::ChatHandle;
use crate::chat::chat_open::open;
use crate::ffi::ffi_client::MarkhorClient;
use crate::ffi::ffi_error::CoreError;

#[uniffi::export]
impl MarkhorClient {
    pub fn open_chat(&self, conversation_id: String) -> Result<Arc<ChatHandle>, CoreError> {
        let ctx = open(self.session.clone(), &conversation_id)?;

        Ok(Arc::new(ChatHandle { ctx }))
    }
}
