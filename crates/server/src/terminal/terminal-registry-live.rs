use markhor_contract::ids::ConversationId;

use crate::sync::poison_lock::lock;
use crate::terminal::registry::Terminals;

impl Terminals {
    /* shells can change folders without server admission */
    pub fn has_live(&self) -> bool {
        lock(&self.inner.state)
            .live
            .values()
            .any(|session| session.shared.ended.borrow().is_none())
    }

    /* ended shells never count as live */
    pub fn live_conversations(&self) -> Vec<ConversationId> {
        let state = lock(&self.inner.state);
        let mut chats: Vec<ConversationId> = state
            .live
            .values()
            .filter(|session| session.shared.ended.borrow().is_none())
            .map(|session| session.conversation)
            .collect();

        chats.sort();
        chats.dedup();

        chats
    }
}
