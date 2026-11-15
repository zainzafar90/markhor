use markhor_contract::background_task::wakeup_pending;
use markhor_contract::ids::ConversationId;

use crate::background::chat_tasks::now_ms;
use crate::notes::wakeup_lost::record_wakeup_lost;
use crate::warm::chats::WarmChats;

impl WarmChats {
    /* the agent's own wake-up still holds its process */
    pub(super) fn wakeup_pending(&self, conversation_id: ConversationId) -> bool {
        self.store
            .background_tasks()
            .wakeup(conversation_id)
            .is_some_and(|due| wakeup_pending(due, now_ms()))
    }

    pub(super) async fn note_lost_wakeup(&self, conversation_id: ConversationId) {
        let meta = self.store.meta();
        let written = self
            .store
            .write(move |tx| record_wakeup_lost(tx, meta, conversation_id))
            .await;

        if let Err(error) = written {
            tracing::error!(%conversation_id, %error, "lost wake-up note not recorded");
        }
    }
}
