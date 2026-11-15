use std::sync::atomic::AtomicU64;
use std::sync::{Arc, Mutex};

use markhor_contract::block::{ConversationStatus, ConversationSummary};
use markhor_contract::event::RunEndStatus;
use tokio::runtime::Handle;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo::{self, LAB_ID, streaming_words};
use crate::chat::chat_demo_created;
use crate::chat::chat_demo_gallery::{GALLERY_ID, gallery_summary};
use crate::chat::chat_demo_settings::{demo_models, settings_of};
use crate::chat::chat_demo_show::{SHOW_TASKS_ID, SHOW_TITLE, is_show, seed_blocks, show_summary};
use crate::chat::chat_demo_stream;
use crate::chat::chat_notifier::ChatNotifier;
use crate::chat::chat_rows::RowStore;
use crate::chat::chat_state::{ChatState, Live, Queued};
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_composer::SendMode;
use crate::inbox::inbox_agent::agent_kind;
use crate::session::session_core::Session;
use crate::session::session_ids::conversation_id;

fn lab_summary(session: &Session) -> Option<ConversationSummary> {
    let mut summary = session.lock().chats.first().cloned()?;

    summary.title = "Lab: 600 turns".to_owned();
    summary.status = ConversationStatus::Idle;
    summary.pending_ask = None;

    Some(summary)
}

fn resolve(session: &Session, id: &str) -> Result<(Option<ConversationSummary>, bool), CoreError> {
    if session.demo && is_show(id) {
        let summary = show_summary(session, id == SHOW_TASKS_ID)
            .ok_or_else(|| CoreError::invalid("no chats yet"))?;

        return Ok((Some(summary), false));
    }

    if session.demo && id == GALLERY_ID {
        let summary = gallery_summary(session).ok_or_else(|| CoreError::invalid("no chats yet"))?;

        return Ok((Some(summary), false));
    }

    if session.demo && id == LAB_ID {
        let summary = lab_summary(session).ok_or_else(|| CoreError::invalid("no chats yet"))?;

        return Ok((Some(summary), true));
    }

    conversation_id(id)?;

    let summary = session.lock().chat(id).cloned();

    /* live chats may be unlisted; list fetched below */
    if summary.is_none() && session.demo {
        return Err(CoreError::invalid("this chat is not in the list"));
    }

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

    let mut live = Live::default();

    if demo && summary.title == SHOW_TITLE {
        seed_blocks(&mut live.blocks);
    }

    ChatState {
        rows,
        older,
        running: false,
        run_id: None,
        stopping: false,
        compacting: None,
        turn_text: Some(String::new()),
        context,
        queued: Vec::new(),
        failed: Vec::new(),
        settings: settings_of(
            summary,
            true,
            demo.then(|| demo_models(agent_kind(summary.harness)))
                .as_ref(),
        ),
        preferred: SendMode::Queue,
        live,
    }
}

fn empty_state(summary: Option<&ConversationSummary>, lab: bool, demo: bool) -> ChatState {
    match summary {
        Some(summary) => state_of(summary, lab, demo),
        None => ChatState {
            rows: RowStore::default(),
            older: Vec::new(),
            running: false,
            run_id: None,
            stopping: false,
            compacting: None,
            turn_text: Some(String::new()),
            context: None,
            queued: Vec::new(),
            failed: Vec::new(),
            settings: crate::chat::chat_demo_settings::unknown_settings(),
            preferred: SendMode::Queue,
            live: Live::default(),
        },
    }
}

#[cfg(test)]
pub fn open(session: Arc<Session>, id: &str) -> Result<Arc<ChatCtx>, CoreError> {
    open_with_ticket(session, id, None)
}

pub fn open_with_ticket(
    session: Arc<Session>,
    id: &str,
    ticket: Option<&str>,
) -> Result<Arc<ChatCtx>, CoreError> {
    let (summary, lab) = resolve(&session, id)?;
    let handle: Handle = session.handle.clone();
    let demo = session.demo;
    let first = session.lock().demo_firsts.get(id).cloned();
    let streams = demo
        && !lab
        && first.is_none()
        && summary
            .as_ref()
            .is_some_and(|each| each.status == ConversationStatus::Running);
    let mut state = empty_state(summary.as_ref(), lab, demo);

    if let Some(text) = first.as_deref() {
        chat_demo_created::seed_first(&mut state, text);
    }

    if let Some(summary) = summary.as_ref()
        && demo
        && !lab
        && failed_run(summary)
    {
        state.failed.push(Queued {
            command_id: "failed-demo".to_owned(),
            text: "Retry the migration with the new config".to_owned(),
            attachments: Vec::new(),
        });
    }

    if streams {
        state.running = true;
        state.run_id = Some("demo-run".to_owned());
        state.turn_text = Some("Fix the flaky sync test".to_owned());
    }

    let epoch = session.epoch_with_ticket(ticket)?;
    let draft_gen = session.drafts.generation();
    let ctx = Arc::new(ChatCtx {
        session,
        id: id.to_owned(),
        fallback: summary
            .clone()
            .filter(|_| lab || (demo && (is_show(id) || id == GALLERY_ID))),
        state: Mutex::new(state),
        notifier: ChatNotifier::new(handle),
        tasks: Mutex::default(),
        epoch,
        draft_gen: AtomicU64::new(draft_gen),
    });

    if streams {
        chat_demo_stream::start(&ctx, "stream", "demo-run", streaming_words());
    }

    if first.is_some() {
        chat_demo_created::start_reply(&ctx);
    }

    if !demo {
        crate::chat::chat_live_open::start(&ctx, summary.is_none());
    }

    Ok(ctx)
}
