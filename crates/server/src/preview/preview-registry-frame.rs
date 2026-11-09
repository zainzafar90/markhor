use markhor_contract::ids::ConversationId;

use super::Previews;
use crate::preview::registry_types::TicketError;

impl Previews {
    /* None: nothing loaded; Err: no slot */
    pub async fn frame_path(
        &self,
        chat: ConversationId,
        slot: u8,
        owner: Option<&str>,
    ) -> Result<Option<String>, TicketError> {
        let table = self.inner.table.lock().await;

        table
            .get(usize::from(slot))
            .and_then(Option::as_ref)
            .filter(|entry| entry.chat == chat)
            .map(|entry| entry.shared.frame.current(owner))
            .ok_or(TicketError::NoSuchSlot)
    }
}
