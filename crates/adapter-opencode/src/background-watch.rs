use std::collections::{HashMap, HashSet};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use markhor_contract::ids::ConversationId;

use crate::http::Endpoint;
use crate::session_api::SessionApi;

#[derive(Debug, Clone)]
pub struct Watched {
    pub endpoint: Endpoint,
    pub directory: String,
    pub children: Vec<String>,
    pub limit: Duration,
}

#[derive(Debug, Default)]
pub struct Watchlist {
    chats: Mutex<HashMap<ConversationId, Watched>>,
}

impl Watchlist {
    fn chats(&self) -> MutexGuard<'_, HashMap<ConversationId, Watched>> {
        self.chats.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn record_children(
        &self,
        conversation_id: ConversationId,
        api: &SessionApi,
        children: &HashSet<String>,
    ) {
        if children.is_empty() {
            return;
        }

        let mut sorted: Vec<String> = children.iter().cloned().collect();

        sorted.sort();
        self.chats().insert(
            conversation_id,
            Watched {
                endpoint: api.endpoint.clone(),
                directory: api.directory.clone(),
                children: sorted,
                limit: api.limit,
            },
        );
    }

    #[cfg(test)]
    pub fn put(&self, conversation_id: ConversationId, watched: Watched) {
        self.chats().insert(conversation_id, watched);
    }

    pub fn forget(&self, conversation_id: ConversationId) {
        self.chats().remove(&conversation_id);
    }

    pub fn all(&self) -> Vec<(ConversationId, Watched)> {
        self.chats()
            .iter()
            .map(|(id, watched)| (*id, watched.clone()))
            .collect()
    }
}
