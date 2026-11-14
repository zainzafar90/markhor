use std::collections::HashMap;
use std::sync::Mutex;

use markhor_contract::background_task::{
    BackgroundTask, BackgroundTasksUpdate, ShowBackgroundTasks, capped,
};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use tokio::sync::broadcast;

use crate::sync::poison_lock::lock;

const UPDATE_BACKLOG: usize = 256;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ChatTasks {
    harness: Option<Harness>,
    tasks: Vec<BackgroundTask>,
    awake: bool,
}

impl ChatTasks {
    fn is_quiet(&self) -> bool {
        self.tasks.is_empty() && !self.awake
    }
}

/* in memory only; empty at boot, cleared when an agent goes */
pub struct BackgroundTasks {
    chats: Mutex<HashMap<ConversationId, ChatTasks>>,
    shown: Mutex<ShowBackgroundTasks>,
    updates: broadcast::Sender<BackgroundTasksUpdate>,
}

impl Default for BackgroundTasks {
    fn default() -> Self {
        Self::new(ShowBackgroundTasks::default())
    }
}

impl BackgroundTasks {
    pub fn new(shown: ShowBackgroundTasks) -> Self {
        Self {
            chats: Mutex::default(),
            shown: Mutex::new(shown),
            updates: broadcast::channel(UPDATE_BACKLOG).0,
        }
    }

    pub fn shown(&self) -> ShowBackgroundTasks {
        *lock(&self.shown)
    }

    pub fn subscribe(&self) -> broadcast::Receiver<BackgroundTasksUpdate> {
        self.updates.subscribe()
    }

    /* the full list; an agent switched off keeps none */
    pub fn set_tasks(
        &self,
        conversation_id: ConversationId,
        harness: Harness,
        tasks: Vec<BackgroundTask>,
    ) {
        let tasks = match self.shown().shows(harness) {
            true => tasks.into_iter().map(BackgroundTask::clipped).collect(),
            false => Vec::new(),
        };

        self.change(conversation_id, harness, |chat| chat.tasks = tasks);
    }

    /* never gated by the switch */
    pub fn set_awake(&self, conversation_id: ConversationId, harness: Harness, awake: bool) {
        self.change(conversation_id, harness, |chat| chat.awake = awake);
    }

    pub fn clear(&self, conversation_id: ConversationId) {
        let gone = lock(&self.chats).remove(&conversation_id);

        if gone.is_some_and(|chat| !chat.is_quiet()) {
            self.announce(conversation_id, &ChatTasks::default());
        }
    }

    /* (tasks, awake) */
    pub fn snapshot(&self, conversation_id: ConversationId) -> (Vec<BackgroundTask>, bool) {
        lock(&self.chats)
            .get(&conversation_id)
            .map_or((Vec::new(), false), |chat| (chat.tasks.clone(), chat.awake))
    }

    /* the first twenty, the full count, awake */
    pub fn listed(&self, conversation_id: ConversationId) -> (Vec<BackgroundTask>, u32, bool) {
        let (tasks, awake) = self.snapshot(conversation_id);
        let (listed, total) = capped(&tasks);

        (listed, total, awake)
    }

    /* an agent turned off loses its lists now */
    pub fn set_shown(&self, shown: ShowBackgroundTasks) {
        *lock(&self.shown) = shown;

        let hidden: Vec<(ConversationId, Harness)> = lock(&self.chats)
            .iter()
            .filter_map(|(id, chat)| chat.harness.map(|harness| (*id, harness)))
            .filter(|(_, harness)| !shown.shows(*harness))
            .collect();

        for (conversation_id, harness) in hidden {
            self.change(conversation_id, harness, |chat| chat.tasks.clear());
        }
    }

    /* one update per chat per change */
    fn change(
        &self,
        conversation_id: ConversationId,
        harness: Harness,
        edit: impl FnOnce(&mut ChatTasks),
    ) {
        let after = {
            let mut chats = lock(&self.chats);
            let chat = chats.entry(conversation_id).or_default();
            let before = chat.clone();

            edit(chat);

            let changed = chat.tasks != before.tasks || chat.awake != before.awake;

            chat.harness.get_or_insert(harness);

            let after = chat.clone();

            if after.is_quiet() {
                chats.remove(&conversation_id);
            }

            changed.then_some(after)
        };

        if let Some(after) = after {
            self.announce(conversation_id, &after);
        }
    }

    fn announce(&self, conversation_id: ConversationId, chat: &ChatTasks) {
        let update = BackgroundTasksUpdate::new(conversation_id, chat.awake, &chat.tasks);

        if self.updates.send(update).is_err() {
            tracing::trace!(%conversation_id, "no stream listens for background tasks");
        }
    }
}

#[cfg(test)]
#[path = "background-tasks-tests.rs"]
mod tests;
