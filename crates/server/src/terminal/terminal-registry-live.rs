use zenro_contract::ids::ConversationId;

use crate::sync::poison_lock::lock;
use crate::terminal::registry::Terminals;

impl Terminals {
    pub fn live_within(&self, folder: &std::path::Path) -> bool {
        let groups: Vec<_> = lock(&self.inner.state)
            .live
            .values()
            .map(|session| session.group())
            .collect();

        groups.into_iter().any(|pid| {
            crate::terminal::process_cwd::blocks_folder(
                crate::terminal::process_cwd::process_cwd(pid),
                folder,
            )
        })
    }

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
