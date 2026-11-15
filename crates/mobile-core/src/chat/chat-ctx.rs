use std::future::Future;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use markhor_contract::block::{ConversationStatus, ConversationSummary};
use markhor_contract::conversation_outcome::LastRunOutcome;
use markhor_contract::event::RunEndStatus;
use tokio::task::JoinHandle;

use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_notifier::ChatNotifier;
use crate::chat::chat_state::ChatState;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::ChatHeader;
use crate::ffi::ffi_records_inbox::CardStatus;
use crate::inbox::inbox_agent::agent_kind;
use crate::inbox::inbox_background::{status_when_awake, tasks_of};
use crate::inbox::inbox_card::status_of;
use crate::inbox::inbox_wakeup::{running_of, wakeup_of};
use crate::session::session_core::Session;

pub struct ChatCtx {
    pub session: Arc<Session>,
    pub id: String,
    pub fallback: Option<ConversationSummary>,
    pub state: Mutex<ChatState>,
    pub notifier: ChatNotifier,
    pub tasks: Mutex<Vec<JoinHandle<()>>>,
    /* the pairing this handle was opened under */
    pub epoch: u64,
    pub draft_gen: AtomicU64,
}

/* the list may lag a live run */
fn header_status(summary: &ConversationSummary, running: bool) -> CardStatus {
    match status_of(summary) {
        CardStatus::NeedsYou => CardStatus::NeedsYou,
        _ if running => CardStatus::Working,
        other => other,
    }
}

impl ChatCtx {
    /* a handle from an earlier pairing does nothing */
    pub fn fence(&self) -> Result<(), CoreError> {
        if self.session.lock().pairing_gen == self.epoch {
            return Ok(());
        }

        Err(CoreError::Unpaired)
    }

    pub fn set_draft(&self, text: &str) -> Result<(), CoreError> {
        self.fence()?;
        self.session
            .drafts
            .set(&self.id, text, self.draft_gen.load(Ordering::SeqCst))
    }

    /* returns only once the text is on disk */
    pub fn save_draft_now(&self, text: &str) -> Result<(), CoreError> {
        self.set_draft(text)?;
        self.session.drafts.flush()
    }

    pub fn draft(&self) -> String {
        if self.fence().is_err() {
            return String::new();
        }

        self.session.drafts.get(&self.id)
    }

    pub fn live(&self) -> bool {
        !self.session.demo
    }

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

    /* keeps the summary in step; every status agrees */
    pub fn settle_summary(&self, outcome: Option<RunEndStatus>) {
        let mut session = self.session.lock();
        let Some(chat) = session
            .chats
            .iter_mut()
            .find(|chat| chat.conversation_id.to_string() == self.id)
        else {
            return;
        };

        chat.attention = None;
        chat.pending_ask = None;

        match outcome {
            None => chat.status = ConversationStatus::Running,
            Some(status) => {
                chat.status = ConversationStatus::Idle;
                chat.output_seq += 1;
                chat.last_run_outcome = Some(LastRunOutcome {
                    status,
                    reason: None,
                });
            }
        }

        drop(session);
        self.session.touch();
        self.changed(&[ChatChange::Header]);
    }

    /* just made, not yet listed: opens as updating */
    fn unlisted_header(&self) -> Option<ChatHeader> {
        if !self.live() {
            return None;
        }

        let state = self.lock();

        Some(ChatHeader {
            conversation_id: self.id.clone(),
            project_name: None,
            title: "New chat".to_owned(),
            status: CardStatus::Working,
            agent: state.settings.agent,
            context_percent: None,
            running: state.running,
            stop_available: false,
            has_older: false,
            updating: true,
            background_tasks: Vec::new(),
            background_total: 0,
            background_running: 0,
            wakeup_at: None,
            last_model_at: None,
            context_tokens: None,
        })
    }

    pub fn header(&self) -> Option<ChatHeader> {
        let Some(summary) = self.summary() else {
            return self.unlisted_header();
        };
        let state = self.lock();
        let project_name = self.session.lock().project_name(&summary);
        let live = self.session.lock().facts.tasks.get(&self.id).cloned();
        let (background_tasks, background_total) = tasks_of(&summary, live.as_ref());

        Some(ChatHeader {
            conversation_id: self.id.clone(),
            project_name,
            title: summary.title.clone(),
            status: status_when_awake(header_status(&summary, state.running), live.as_ref()),
            agent: agent_kind(summary.harness),
            context_percent: state.context,
            running: state.running,
            stop_available: state.running && !state.stopping,
            has_older: state.has_older(),
            updating: self.session.lock().updating || (self.live() && !state.live.loaded),
            background_running: running_of(&background_tasks, background_total),
            wakeup_at: wakeup_of(&summary, live.as_ref()),
            last_model_at: summary.last_model_at.clone(),
            context_tokens: summary.context_tokens,
            background_tasks,
            background_total,
        })
    }
}

impl Drop for ChatCtx {
    fn drop(&mut self) {
        let tasks = self.tasks.get_mut().unwrap_or_else(PoisonError::into_inner);

        tasks.iter().for_each(JoinHandle::abort);
    }
}

#[cfg(test)]
#[path = "chat-draft-flush-tests.rs"]
mod draft_flush_tests;
