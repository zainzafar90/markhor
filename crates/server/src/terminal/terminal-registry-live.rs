use zenro_contract::ids::ConversationId;

use crate::sync::poison_lock::lock;
use crate::terminal::registry::Terminals;

impl Terminals {
    /* chats with a shell still running; ended ones do not count */
    pub fn live_conversations(&self) -> Vec<ConversationId> {
        let state = lock(&self.inner.state);
        let mut chats: Vec<ConversationId> = state
            .live
            .values()
            .map(|session| session.conversation)
            .collect();

        chats.sort();
        chats.dedup();

        chats
    }
}
