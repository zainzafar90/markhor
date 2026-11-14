use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_run_check::{check_run, require_run};
use std::sync::Arc;

use markhor_contract::event::RunEndStatus;
use markhor_contract::ids::CommandId;

use crate::chat::chat_composer::{Facts, steer_item_gate};
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo_stream;
use crate::chat::chat_state::{ChatState, Queued};
use crate::chat::chat_steer::{SendChoice, SteerInput, choose_send, steer_gate};
use crate::chat::chat_upload_track::phase_in;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::{AttachmentView, RowBody, RunEndKind, SendState};
use crate::ffi::ffi_records_composer::{SendMode, SendReceipt, SteerAvailability};

const ALL: [ChatChange; 3] = [ChatChange::Rows, ChatChange::Header, ChatChange::Composer];

pub fn demo_load_older(ctx: &Arc<ChatCtx>) -> Result<(), CoreError> {
    let mut state = ctx.lock();
    let Some(page) = state.older.pop() else {
        return Ok(());
    };

    state.rows.prepend(page);
    drop(state);
    ctx.changed(&ALL);

    Ok(())
}

fn user_row(command_id: &str, text: &str, state: SendState) -> (String, RowBody) {
    user_row_with(command_id, text, state, Vec::new())
}

fn user_row_with(
    command_id: &str,
    text: &str,
    state: SendState,
    attachments: Vec<AttachmentView>,
) -> (String, RowBody) {
    (
        format!("u:{command_id}"),
        RowBody::User {
            text: text.to_owned(),
            attachments,
            state,
            command_id: Some(command_id.to_owned()),
            sent_at: None,
            recovery: Vec::new(),
            agent: None,
        },
    )
}

fn begin_reply(ctx: &Arc<ChatCtx>, command_id: &str) {
    ctx.settle_summary(None);
    let run = format!("run-{command_id}");

    ctx.lock().running = true;
    ctx.lock().run_id = Some(run.clone());
    chat_demo_stream::start(
        ctx,
        &format!("a:{command_id}"),
        &run,
        vec![
            "Working", "on", "that", "now", "with", "the", "settings", "file", "open.",
        ],
    );
}

pub fn demo_send(
    ctx: &Arc<ChatCtx>,
    facts: &Facts,
    text: &str,
    attachments: Vec<String>,
    mode: SendMode,
    expected_run_id: Option<String>,
) -> Result<SendReceipt, CoreError> {
    if text.trim().is_empty() && attachments.is_empty() {
        return Err(CoreError::invalid("write a message first"));
    }

    let command_id = CommandId::new_v7().to_string();
    let mut state = ctx.lock();

    if mode == SendMode::Steer {
        require_run(&state, expected_run_id.as_deref())?;
    } else {
        check_run(&state, expected_run_id.as_deref())?;
    }

    let gate = steer_gate(&SteerInput {
        run_id: state.run_id.as_deref().filter(|_| state.running),
        turn_text: state.turn_text.as_deref(),
        can_steer: facts.can_steer,
        stopping: state.stopping,
        offline: facts.offline,
        staged: u32::try_from(attachments.len()).unwrap_or(u32::MAX),
        text,
    });
    let used = match choose_send(&gate, mode) {
        SendChoice::Blocked(reason) => {
            return Err(CoreError::Invalid { reason });
        }
        SendChoice::Queue => SendMode::Queue,
        SendChoice::Steer => SendMode::Steer,
    };

    if state.running && used == SendMode::Queue {
        state.queued.push(Queued {
            command_id: command_id.clone(),
            text: text.to_owned(),
            attachments,
        });
    } else {
        let views = attachments.iter().map(|id| demo_view(&state, id)).collect();
        let (key, body) = user_row_with(&command_id, text, SendState::Sent, views);

        state.rows.push(&key, body);
        state.turn_text = Some(text.to_owned());
    }

    let idle = !state.running;

    drop(state);

    if idle {
        begin_reply(ctx, &command_id);
    }

    ctx.changed(&ALL);

    Ok(SendReceipt {
        command_id,
        mode: used,
    })
}

pub fn demo_remove_queued(ctx: &Arc<ChatCtx>, command_id: &str) -> Result<(), CoreError> {
    let mut state = ctx.lock();
    let at = state.queued_at(command_id).ok_or(CoreError::NotPending)?;

    state.queued.remove(at);
    drop(state);
    ctx.changed(&[ChatChange::Composer]);

    Ok(())
}

pub fn demo_send_now(
    ctx: &Arc<ChatCtx>,
    facts: &Facts,
    command_id: &str,
    expected_run_id: Option<String>,
) -> Result<(), CoreError> {
    let mut state = ctx.lock();

    require_run(&state, expected_run_id.as_deref())?;

    let at = state.queued_at(command_id).ok_or(CoreError::NotPending)?;

    match steer_item_gate(&state, facts, &state.queued[at]) {
        SteerAvailability::Ready { .. } => {}
        SteerAvailability::Off { reason } => return Err(CoreError::Invalid { reason }),
        SteerAvailability::Hidden { .. } => return Err(CoreError::RunChanged),
    }

    let item = state.queued.remove(at);
    let (key, body) = user_row(&item.command_id, &item.text, SendState::Sent);

    state.rows.push(&key, body);
    drop(state);
    ctx.changed(&ALL);

    Ok(())
}

pub fn demo_stop(ctx: &Arc<ChatCtx>, expected_run_id: &str) -> Result<(), CoreError> {
    let mut state = ctx.lock();

    check_run(&state, Some(expected_run_id))?;

    if state.stopping {
        return Err(CoreError::NotPending);
    }

    state.running = false;
    state.run_id = None;
    state.rows.push(
        "end:stopped",
        RowBody::RunEnd {
            kind: RunEndKind::Stopped,
            label: "Stopped by you".to_owned(),
        },
    );
    drop(state);
    ctx.settle_summary(Some(RunEndStatus::Interrupted));
    ctx.changed(&ALL);

    Ok(())
}

fn demo_view(state: &ChatState, id: &str) -> AttachmentView {
    let held = state.live.staged.get(id);

    AttachmentView {
        attachment_id: id.to_owned(),
        name: held.map_or_else(|| "image".to_owned(), |file| file.name.clone()),
        mime: held.map_or_else(|| "image/png".to_owned(), |file| file.mime.clone()),
        is_image: held.is_none_or(|file| file.is_image),
        size: held.map_or(0, |file| file.size),
        upload: phase_in(state, id),
    }
}
