use std::future::Future;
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
use crate::inbox::inbox_card::status_of;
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
    pub draft_gen: u64,
}

/* the lab chat has no list entry, so its own run state decides */
fn header_status(summary: &ConversationSummary, running: bool, listed: bool) -> CardStatus {
    if running && !listed {
        return CardStatus::Working;
    }

    status_of(summary)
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
        self.session.drafts.set(&self.id, text, self.draft_gen)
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

    /* keeps the list's summary in step so every status reads the same */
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

    /* a chat just made, before the list has it: it opens and shows as updating */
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
        })
    }

    pub fn header(&self) -> Option<ChatHeader> {
        let Some(summary) = self.summary() else {
            return self.unlisted_header();
        };
        let state = self.lock();
        let project_name = self.session.lock().project_name(&summary);

        Some(ChatHeader {
            conversation_id: self.id.clone(),
            project_name,
            title: summary.title.clone(),
            status: header_status(&summary, state.running, self.fallback.is_none()),
            agent: agent_kind(summary.harness),
            context_percent: state.context,
            running: state.running,
            stop_available: state.running && !state.stopping,
            has_older: state.has_older(),
            updating: self.session.lock().updating || (self.live() && !state.live.loaded),
        })
    }
}

impl Drop for ChatCtx {
    fn drop(&mut self) {
        let tasks = self.tasks.get_mut().unwrap_or_else(PoisonError::into_inner);

        tasks.iter().for_each(JoinHandle::abort);
    }
}
