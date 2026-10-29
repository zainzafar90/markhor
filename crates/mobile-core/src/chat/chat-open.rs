use std::sync::{Arc, Mutex};

use tokio::runtime::Handle;
use zenro_contract::block::{ConversationStatus, ConversationSummary};
use zenro_contract::event::RunEndStatus;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo::{self, LAB_ID, streaming_words};
use crate::chat::chat_demo_settings::settings_of;
use crate::chat::chat_demo_stream;
use crate::chat::chat_notifier::ChatNotifier;
use crate::chat::chat_rows::RowStore;
use crate::chat::chat_state::{ChatState, Queued};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::SendMode;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;

fn lab_summary(session: &Session) -> Option<ConversationSummary> {
    let mut summary = session.lock().chats.first().cloned()?;

    summary.title = "Lab: 600 turns".to_owned();
    summary.status = ConversationStatus::Idle;
    summary.pending_ask = None;

    Some(summary)
}

fn resolve(session: &Session, id: &str) -> Result<(ConversationSummary, bool), CoreError> {
    if session.demo && id == LAB_ID {
        let summary = lab_summary(session).ok_or_else(|| CoreError::invalid("no chats yet"))?;

        return Ok((summary, true));
    }

    conversation_id(id)?;

    let summary = session
        .lock()
        .chat(id)
        .cloned()
        .ok_or_else(|| CoreError::invalid("this chat is not in the list"))?;

    Ok((summary, false))
}

fn failed_run(summary: &ConversationSummary) -> bool {
    summary
        .last_run_outcome
        .as_ref()
        .is_some_and(|outcome| outcome.status == RunEndStatus::Failed)
}

fn state_of(summary: &ConversationSummary, lab: bool, demo: bool) -> ChatState {
    let mut rows = RowStore::default();
    let mut older = Vec::new();
    let mut context = None;

    if demo {
        let seed = chat_demo::seed(summary, lab);

        seed.rows
            .into_iter()
            .for_each(|(key, body)| rows.push(&key, body));
        older = seed.older;
        context = Some(seed.context);
    }

    ChatState {
        rows,
        older,
        running: false,
        run_id: None,
        stopping: false,
        turn_text: String::new(),
        context,
        queued: Vec::new(),
        failed: Vec::new(),
        settings: settings_of(summary, true),
        preferred: SendMode::Queue,
    }
}

pub fn open(session: Arc<Session>, id: &str) -> Result<Arc<ChatCtx>, CoreError> {
    let (summary, lab) = resolve(&session, id)?;
    let handle: Handle = session.handle.clone();
    let demo = session.demo;
    let streams = demo && !lab && summary.status == ConversationStatus::Running;
    let mut state = state_of(&summary, lab, demo);

    if demo && !lab && failed_run(&summary) {
        state.failed.push(Queued {
            command_id: "failed-demo".to_owned(),
            text: "Retry the migration with the new config".to_owned(),
            attachments: Vec::new(),
        });
    }

    if streams {
        state.running = true;
        state.run_id = Some("demo-run".to_owned());
        state.turn_text = "Fix the flaky sync test".to_owned();
    }

    let ctx = Arc::new(ChatCtx {
        session,
        id: id.to_owned(),
        fallback: lab.then(|| summary.clone()),
        state: Mutex::new(state),
        notifier: ChatNotifier::new(handle),
        tasks: Mutex::default(),
    });

    if streams {
        chat_demo_stream::start(&ctx, "stream", streaming_words());
    }

    Ok(ctx)
}
