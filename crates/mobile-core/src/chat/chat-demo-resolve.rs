use std::sync::Arc;

use markhor_contract::ids::CommandId;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::{RowBody, SendState};
use crate::ffi::ffi_records_composer::SendResolution;

fn user_row(command_id: &str, text: &str, state: SendState) -> (String, RowBody) {
    (
        format!("u:{command_id}"),
        RowBody::User {
            text: text.to_owned(),
            attachments: Vec::new(),
            state,
            command_id: Some(command_id.to_owned()),
            sent_at: None,
        },
    )
}

/* the row keeps its text, attachments and time; only its state moves */
fn move_state(ctx: &ChatCtx, command_id: &str, next: SendState) {
    let mut state = ctx.lock();
    let key = format!("u:{command_id}");
    let Some(mut body) = state.rows.get(&key).map(|row| row.body.clone()) else {
        return;
    };

    if let RowBody::User { state: own, .. } = &mut body {
        *own = next;
    }

    state.rows.update(&key, body);
}

fn row_state(ctx: &ChatCtx, command_id: &str) -> Option<SendState> {
    let state = ctx.lock();

    match &state.rows.get(&format!("u:{command_id}"))?.body {
        RowBody::User { state, .. } => Some(*state),
        _ => None,
    }
}

fn failed_at(ctx: &ChatCtx, command_id: &str) -> Option<usize> {
    let state = ctx.lock();

    state
        .failed
        .iter()
        .position(|item| item.command_id == command_id)
}

/* the old row stays as a record; the text goes again under a fresh id */
fn resend_unknown(ctx: &ChatCtx, command_id: &str) -> String {
    let text = match ctx
        .lock()
        .rows
        .get(&format!("u:{command_id}"))
        .map(|row| &row.body)
    {
        Some(RowBody::User { text, .. }) => text.clone(),
        _ => String::new(),
    };
    let fresh = CommandId::new_v7().to_string();
    let (key, body) = user_row(&fresh, &text, SendState::Sent);

    move_state(ctx, command_id, SendState::Cancelled);
    ctx.lock().rows.push(&key, body);

    fresh
}

fn on_row(
    ctx: &ChatCtx,
    command_id: &str,
    sent: SendState,
    action: SendResolution,
) -> Result<(), CoreError> {
    match (sent, action) {
        /* the same id: the server replays its receipt if it had it */
        (SendState::Unconfirmed, SendResolution::Retry) => {
            move_state(ctx, command_id, SendState::Sent)
        }
        (SendState::Unconfirmed, SendResolution::Discard) => {
            ctx.lock().rows.remove(&format!("u:{command_id}"));
        }
        /* an unknown outcome is resolved, never erased */
        (SendState::DispatchUnknown, SendResolution::MarkDone) => {
            move_state(ctx, command_id, SendState::Sent);
        }
        (SendState::DispatchUnknown, SendResolution::Cancel) => {
            move_state(ctx, command_id, SendState::Cancelled);
        }
        _ => return Err(CoreError::invalid("that does not apply to this message")),
    }

    Ok(())
}

/* returns the command id the message now carries */
pub fn demo_resolve(
    ctx: &Arc<ChatCtx>,
    command_id: &str,
    action: SendResolution,
) -> Result<String, CoreError> {
    let mut used = command_id.to_owned();
    let queued = ctx.lock().queued_at(command_id);

    if let Some(at) = queued {
        if action != SendResolution::Cancel {
            return Err(CoreError::invalid("a queued message can only be removed"));
        }

        ctx.lock().queued.remove(at);
    } else if let Some(at) = failed_at(ctx, command_id) {
        let item = ctx.lock().failed.remove(at);

        match action {
            /* a failed run's message goes again as a new command */
            SendResolution::Retry | SendResolution::SendAsNew => {
                used = CommandId::new_v7().to_string();

                let (key, body) = user_row(&used, &item.text, SendState::Sent);

                ctx.lock().rows.push(&key, body);
            }
            SendResolution::Cancel => {}
            SendResolution::MarkDone | SendResolution::Stop | SendResolution::Discard => {
                ctx.lock().failed.insert(at, item);

                return Err(CoreError::invalid("that does not apply to this message"));
            }
        }
    } else {
        let sent = row_state(ctx, command_id).ok_or(CoreError::NotPending)?;

        if sent == SendState::DispatchUnknown && action == SendResolution::SendAsNew {
            used = resend_unknown(ctx, command_id);
        } else {
            on_row(ctx, command_id, sent, action)?;
        }
    }

    ctx.changed(&[ChatChange::Rows, ChatChange::Composer]);

    Ok(used)
}
