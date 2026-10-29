use std::sync::Arc;

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_notifier::ChatChange;
use crate::ffi::ffi_error::CoreError;
use crate::ffi::ffi_records_chat::{RowBody, SendState};
use crate::ffi::ffi_records_composer::SendResolution;

fn resend(ctx: &ChatCtx, command_id: &str, text: &str) {
    let mut state = ctx.lock();
    let key = format!("u:{command_id}");
    let body = RowBody::User {
        text: text.to_owned(),
        attachments: Vec::new(),
        state: SendState::Sent,
        command_id: Some(command_id.to_owned()),
        sent_at: None,
    };

    state.rows.push(&key, body);
}

fn row_state(ctx: &ChatCtx, command_id: &str) -> Option<(SendState, String)> {
    let state = ctx.lock();

    match &state.rows.get(&format!("u:{command_id}"))?.body {
        RowBody::User { state, text, .. } => Some((*state, text.clone())),
        _ => None,
    }
}

fn on_row(
    ctx: &ChatCtx,
    command_id: &str,
    sent: SendState,
    text: &str,
    action: SendResolution,
) -> Result<(), CoreError> {
    match (sent, action) {
        (SendState::Unconfirmed, SendResolution::Retry) => resend(ctx, command_id, text),
        (SendState::DispatchUnknown, SendResolution::MarkDone) => resend(ctx, command_id, text),
        (SendState::Unconfirmed | SendState::DispatchUnknown, SendResolution::Cancel) => {
            ctx.lock().rows.remove(&format!("u:{command_id}"));
        }
        _ => return Err(CoreError::invalid("that does not apply to this message")),
    }

    Ok(())
}

fn failed_at(ctx: &ChatCtx, command_id: &str) -> Option<usize> {
    let state = ctx.lock();

    state
        .failed
        .iter()
        .position(|item| item.command_id == command_id)
}

pub fn demo_resolve(
    ctx: &Arc<ChatCtx>,
    command_id: &str,
    action: SendResolution,
) -> Result<(), CoreError> {
    let queued = ctx.lock().queued_at(command_id);

    if let Some(at) = queued {
        if action != SendResolution::Cancel {
            return Err(CoreError::invalid("a queued message can only be removed"));
        }

        ctx.lock().queued.remove(at);
    } else if let Some(at) = failed_at(ctx, command_id) {
        let item = ctx.lock().failed.remove(at);

        match action {
            SendResolution::Retry => resend(ctx, command_id, &item.text),
            SendResolution::Cancel => {}
            SendResolution::MarkDone => {
                ctx.lock().failed.insert(at, item);

                return Err(CoreError::invalid("that does not apply to this message"));
            }
        }
    } else {
        let (sent, text) = row_state(ctx, command_id).ok_or(CoreError::NotPending)?;

        on_row(ctx, command_id, sent, &text, action)?;
    }

    ctx.changed(&[ChatChange::Rows, ChatChange::Composer]);

    Ok(())
}
