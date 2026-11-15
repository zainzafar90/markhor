use crate::ffi::ffi_fleet::MarkhorFleet;

#[uniffi::export]
impl MarkhorFleet {
    pub fn is_kept_on_deck(&self, server_id: String, conversation_id: String) -> bool {
        let Some(slot) = self.inner.slot(&server_id) else {
            return false;
        };

        slot.client.session.lock().chats.iter().any(|chat| {
            chat.conversation_id.to_string() == conversation_id && chat.marks.keep_on_deck
        })
    }
}
