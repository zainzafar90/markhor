use std::collections::HashMap;
use std::sync::Mutex;

use markhor_contract::background_task::{
    BackgroundTask, BackgroundTasksUpdate, ShowBackgroundTasks, capped, wakeup_pending, wakeup_task,
};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use tokio::sync::broadcast;

use crate::sync::poison_lock::lock;

const UPDATE_BACKLOG: usize = 256;

pub fn now_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |since| {
            u64::try_from(since.as_millis()).unwrap_or(u64::MAX)
        })
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
struct ChatTasks {
    harness: Option<Harness>,
    tasks: Vec<BackgroundTask>,
    awake: bool,
    /* epoch ms of the agent's own wake-up */
    wakeup_ms: Option<u64>,
}

impl ChatTasks {
    fn is_quiet(&self) -> bool {
        self.tasks.is_empty() && !self.awake && self.wakeup_ms.is_none()
    }

    /* shown while due and the switch is on */
    fn shown_wakeup(&self, shown: ShowBackgroundTasks, now_ms: u64) -> Option<u64> {
        let visible = self.harness.is_none_or(|harness| shown.shows(harness));

        self.wakeup_ms
            .filter(|due| visible && wakeup_pending(*due, now_ms))
    }

    /* the wake-up rides last */
    fn listed_tasks(&self, shown: ShowBackgroundTasks, now_ms: u64) -> Vec<BackgroundTask> {
        let mut tasks = self.tasks.clone();

        if self.shown_wakeup(shown, now_ms).is_some() {
            tasks.push(wakeup_task());
        }

        tasks
    }
}

/* memory only; cleared when an agent goes */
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

    /* kept when tasks hide; the reaper reads it */
    pub fn set_wakeup(
        &self,
        conversation_id: ConversationId,
        harness: Harness,
        due_ms: Option<u64>,
    ) {
        self.change(conversation_id, harness, |chat| chat.wakeup_ms = due_ms);
    }

    /* the chat list shows epoch ms */
    pub fn wakeup_shown(&self, conversation_id: ConversationId) -> Option<u64> {
        let shown = self.shown();

        lock(&self.chats)
            .get(&conversation_id)
            .and_then(|chat| chat.shown_wakeup(shown, now_ms()))
    }

    pub fn wakeup(&self, conversation_id: ConversationId) -> Option<u64> {
        lock(&self.chats)
            .get(&conversation_id)
            .and_then(|chat| chat.wakeup_ms)
    }

    pub fn clear(&self, conversation_id: ConversationId) {
        let gone = lock(&self.chats).remove(&conversation_id);

        if gone.is_some_and(|chat| !chat.is_quiet()) {
            self.announce(conversation_id, &ChatTasks::default());
        }
    }

    pub fn snapshot(&self, conversation_id: ConversationId) -> (Vec<BackgroundTask>, bool) {
        let shown = self.shown();

        lock(&self.chats)
            .get(&conversation_id)
            .map_or((Vec::new(), false), |chat| {
                (chat.listed_tasks(shown, now_ms()), chat.awake)
            })
    }

    pub fn listed(&self, conversation_id: ConversationId) -> (Vec<BackgroundTask>, u32, bool) {
        let (tasks, awake) = self.snapshot(conversation_id);
        let (listed, total) = capped(&tasks);

        (listed, total, awake)
    }

    pub fn set_shown(&self, shown: ShowBackgroundTasks) {
        *lock(&self.shown) = shown;

        let hidden: Vec<(ConversationId, Harness)> = lock(&self.chats)
            .iter()
            .filter_map(|(id, chat)| chat.harness.map(|harness| (*id, harness)))
            .filter(|(_, harness)| !shown.shows(*harness))
            .collect();

        for (conversation_id, harness) in hidden {
            self.change(conversation_id, harness, |chat| chat.tasks.clear());

            let waiting = lock(&self.chats)
                .get(&conversation_id)
                .filter(|chat| chat.wakeup_ms.is_some())
                .cloned();

            /* the hidden wake-up leaves the list too */
            if let Some(chat) = waiting {
                self.announce(conversation_id, &chat);
            }
        }
    }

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

            let changed = chat.tasks != before.tasks
                || chat.awake != before.awake
                || chat.wakeup_ms != before.wakeup_ms;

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
        let tasks = chat.listed_tasks(self.shown(), now_ms());
        let update = BackgroundTasksUpdate::new(conversation_id, chat.awake, &tasks);

        if self.updates.send(update).is_err() {
            tracing::trace!(%conversation_id, "no stream listens for background tasks");
        }
    }
}

#[cfg(test)]
#[path = "background-tasks-tests.rs"]
mod tests;
