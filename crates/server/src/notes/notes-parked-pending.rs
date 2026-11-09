use std::sync::{Mutex, PoisonError};

use markhor_contract::ids::ConversationId;
use markhor_contract::subagent_update::SubagentUpdate;

const PENDING_LIMIT: usize = 32;

/* child updates beating their card; newest per tool */
#[derive(Default)]
pub struct ParkedPending {
    held: Mutex<Vec<(ConversationId, SubagentUpdate)>>,
}

impl ParkedPending {
    pub fn put(&self, conversation_id: ConversationId, update: &SubagentUpdate) {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);

        held.retain(|(chat, held)| (*chat, &held.tool_id) != (conversation_id, &update.tool_id));
        held.push((conversation_id, update.clone()));

        if held.len() > PENDING_LIMIT {
            held.remove(0);
        }
    }

    pub fn take(&self, conversation_id: ConversationId) -> Vec<SubagentUpdate> {
        let mut held = self.held.lock().unwrap_or_else(PoisonError::into_inner);
        let (mine, rest) = held
            .drain(..)
            .partition::<Vec<_>, _>(|(chat, _)| *chat == conversation_id);

        *held = rest;

        mine.into_iter().map(|(_, update)| update).collect()
    }
}
