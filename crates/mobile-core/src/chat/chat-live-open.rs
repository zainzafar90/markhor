use std::sync::Arc;

use crate::cache::cache_outbox::Phase;
use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_demo_settings::settings_of;
use crate::chat::chat_live::reproject;
use crate::chat::chat_live_load::load_with_retry;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_state::Pending;
use crate::ffi::ffi_records_chat::SendState;

pub const UNREADABLE: &str = "Saved messages could not be read. Sending is paused.";

pub fn start(ctx: &Arc<ChatCtx>, needs_summary: bool) {
    ctx.session.register_chat(ctx);
    seed_retried(ctx);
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

        drop(ctx);
        load_with_retry(weak).await;
    });
}

impl ChatCtx {
    /* re-read saved sends after a blocked read */
    pub fn reseed_saved(&self) {
        if self.lock().live.outbox_error.is_some() {
            seed_pending(self);
            self.changed(&[ChatChange::Composer, ChatChange::Rows]);
        }
    }
}

/* settings come from the list entry once known */
pub(crate) fn adopt_summary(ctx: &ChatCtx) {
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

/* retries that went through before a relaunch */
fn seed_retried(ctx: &ChatCtx) {
    let Some(pairing_id) = ctx.pairing_id() else {
        return;
    };

    match ctx.session.retried.load(&pairing_id) {
        Ok(ids) => ctx.lock().live.retried.extend(ids),
        Err(error) => tracing::warn!(class = error.class(), "retried sends could not be read"),
    }
}

/* unacknowledged sends: delivering, or held for user */
pub(crate) fn seed_pending(ctx: &ChatCtx) {
    let Some(origin) = ctx.origin() else {
        return;
    };
    let pairing_id = ctx
        .session
        .lock()
        .pairing
        .as_ref()
        .map(|each| each.pairing_id.clone())
        .unwrap_or_default();
    let saved = ctx.session.outbox.shown(&origin, &pairing_id);
    let mut state = ctx.lock();

    state.live.outbox_error = None;

    let saved = match saved {
        Ok(saved) => saved,
        Err(error) => {
            tracing::warn!(class = error.class(), "saved sends could not be read");
            state.live.outbox_error = Some(UNREADABLE.to_owned());

            return;
        }
    };

    for item in saved
        .into_iter()
        .filter(|item| item.conversation_id == ctx.id)
    {
        let shown = match item.phase {
            Phase::Deliver => SendState::Sending,
            Phase::Held if item.rejected.is_some() => SendState::Rejected,
            Phase::Held => SendState::Unconfirmed,
        };

        state.live.pending.push(Pending {
            command: item.command,
            state: shown,
            files: item.files,
            reason: item.rejected,
        });
    }

    reproject(&ctx.id, &mut state, None);
}
