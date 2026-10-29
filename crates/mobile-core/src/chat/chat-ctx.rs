use std::future::Future;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use tokio::task::JoinHandle;
use zenro_contract::block::{ConversationStatus, ConversationSummary};

use crate::chat::chat_notifier::ChatNotifier;
use crate::chat::chat_state::ChatState;
use crate::ffi::ffi_records_chat::{ChatChange, ChatHeader, ChatStatus};
use crate::inbox::inbox_agent::agent_kind;
use crate::session::session_core::Session;

pub struct ChatCtx {
    pub session: Arc<Session>,
    pub id: String,
    pub fallback: Option<ConversationSummary>,
    pub state: Mutex<ChatState>,
    pub notifier: ChatNotifier,
    pub tasks: Mutex<Vec<JoinHandle<()>>>,
}

fn status_of(summary: &ConversationSummary, running: bool) -> ChatStatus {
    if running {
        return ChatStatus::Working;
    }

    match summary.status {
        ConversationStatus::Idle => ChatStatus::Idle,
        ConversationStatus::Queued => ChatStatus::Queued,
        ConversationStatus::Running => ChatStatus::Working,
        ConversationStatus::Paused => ChatStatus::Paused,
        ConversationStatus::NeedsAttention => ChatStatus::NeedsYou,
    }
}

impl ChatCtx {
    pub fn lock(&self) -> MutexGuard<'_, ChatState> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn summary(&self) -> Option<ConversationSummary> {
        let live = self.session.lock().chat(&self.id).cloned();

        live.or_else(|| self.fallback.clone())
    }

    pub fn changed(&self, changes: &[ChatChange]) {
        changes
            .iter()
            .for_each(|change| self.notifier.notify(*change));
    }

    pub fn spawn<F>(&self, work: F)
    where
        F: Future<Output = ()> + Send + 'static,
    {
        let task = self.session.handle.spawn(work);

        self.tasks
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(task);
    }

    pub fn header(&self) -> Option<ChatHeader> {
        let summary = self.summary()?;
        let state = self.lock();
        let project_name = self.session.lock().project_name(&summary);

        Some(ChatHeader {
            conversation_id: self.id.clone(),
            project_name,
            title: summary.title.clone(),
            status: status_of(&summary, state.running),
            agent: agent_kind(summary.harness),
            context_percent: state.context,
            running: state.running,
            stop_available: state.running && !state.stopping,
            has_older: state.has_older(),
            updating: self.session.lock().updating,
        })
    }
}

impl Drop for ChatCtx {
    fn drop(&mut self) {
        let tasks = self.tasks.get_mut().unwrap_or_else(PoisonError::into_inner);

        tasks.iter().for_each(JoinHandle::abort);
    }
}
