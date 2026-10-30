use std::collections::HashSet;
use std::sync::{Mutex, MutexGuard};

use markhor_contract::ids::ConversationId;

use crate::sync::poison_lock::lock;

/* the dispatcher skips these until reconciled */
#[derive(Default)]
pub struct Recovering {
    held: Mutex<HashSet<ConversationId>>,
}

impl Recovering {
    pub fn hold(&self, conversation_id: ConversationId) {
        self.lock().insert(conversation_id);
    }

    /* false: already held, by a reconcile or another command */
    pub fn try_hold(&self, conversation_id: ConversationId) -> bool {
        self.lock().insert(conversation_id)
    }

    pub fn release(&self, conversation_id: ConversationId) {
        self.lock().remove(&conversation_id);
    }

    pub fn holds(&self, conversation_id: ConversationId) -> bool {
        self.lock().contains(&conversation_id)
    }

    fn lock(&self) -> MutexGuard<'_, HashSet<ConversationId>> {
        lock(&self.held)
    }
}
