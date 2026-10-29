use std::sync::Arc;

use crate::cache::cache_outbox::Disposition;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo_settings::settings_of;
use crate::chat::chat_live::reproject;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_state::Pending;
use crate::ffi::ffi_records_chat::SendState;

/* a live chat paints its cache, learns its summary if needed, then reads the tail */
pub fn start(ctx: &Arc<ChatCtx>, needs_summary: bool) {
    ctx.session.register_chat(ctx);
    ctx.paint_cache();
    seed_pending(ctx);

    let weak = Arc::downgrade(ctx);

    ctx.spawn(async move {
        let Some(ctx) = weak.upgrade() else {
            return;
        };

        if needs_summary {
            if let Err(error) = ctx.session.refresh_list().await {
                tracing::debug!(
                    class = error.class(),
                    "list fetch for an unlisted chat failed"
                );
            }

            adopt_summary(&ctx);
        }

        if let Err(error) = ctx.load_tail().await {
            tracing::debug!(class = error.class(), "chat tail failed");
        }
    });
}

/* settings come from the list entry once it is known */
fn adopt_summary(ctx: &ChatCtx) {
    let Some(summary) = ctx.summary() else {
        return;
    };

    ctx.lock().settings = settings_of(&summary, true, None);
    ctx.changed(&[
        ChatChange::Header,
        ChatChange::Settings,
        ChatChange::Composer,
    ]);
}

/* sends not yet on the server, and the decisions made about them */
fn seed_pending(ctx: &ChatCtx) {
    let Some(origin) = ctx.origin() else {
        return;
    };
    let (Ok(saved), Ok(records)) = (
        ctx.session.outbox.pending(&origin),
        ctx.session.outbox.records(&origin),
    ) else {
        return;
    };
    let mut state = ctx.lock();

    for item in saved
        .into_iter()
        .chain(records)
        .filter(|item| item.conversation_id == ctx.id)
    {
        let Some(shown) = shown_as(item.disposition) else {
            continue;
        };

        if item.disposition == Disposition::CancelledUnknown {
            state
                .live
                .uncertain
                .insert(item.command.command_id.to_string());
        }

        state.live.pending.push(Pending {
            command: item.command,
            state: shown,
        });
    }

    reproject(&ctx.id, &mut state, None);
}

/* a cancel still owed to the server shows as the server's own row */
fn shown_as(disposition: Disposition) -> Option<SendState> {
    match disposition {
        Disposition::Deliver => Some(SendState::Unconfirmed),
        Disposition::MayHaveRun => Some(SendState::DispatchUnknown),
        Disposition::CancelledUnknown => Some(SendState::CancelledUnknown),
        Disposition::Done => Some(SendState::Sent),
        Disposition::ResolvePending => None,
    }
}
