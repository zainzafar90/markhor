use crate::chat::chat_compacting::with_compacting;
use crate::chat::chat_live_resolve::queued_items;
use crate::chat::chat_state::{ChatState, Queued};
use crate::chat::chat_steer::{SteerInput, default_mode, steer_gate};
use crate::chat::chat_wait::wait_state;
use crate::ffi::ffi_records_chat::SendState;
use crate::ffi::ffi_records_composer::{
    ComposerState, QueuedMessage, SendResolution, SteerAvailability,
};
use crate::ffi::ffi_records_show::ClosingBox;
use crate::show::show_closing::closing_box;

pub struct Facts {
    pub can_steer: bool,
    pub offline: bool,
    pub awaiting_user: bool,
}

/* which resolutions the contract allows for each state */
pub fn resolutions_for(state: SendState) -> Vec<SendResolution> {
    match state {
        SendState::Queued | SendState::Steering => vec![SendResolution::Cancel],
        SendState::Sending => vec![SendResolution::Stop],
        SendState::Unconfirmed => vec![SendResolution::Retry, SendResolution::Discard],
        SendState::Rejected => vec![SendResolution::Discard],
        SendState::Failed | SendState::Interrupted => vec![SendResolution::Retry],
        SendState::DispatchUnknown => vec![
            SendResolution::MarkDone,
            SendResolution::SendAsNew,
            SendResolution::Cancel,
        ],
        SendState::Sent | SendState::Checking | SendState::Cancelled => Vec::new(),
    }
}

/* Send now is a steer; whole gate applies */
pub fn steer_item_gate(state: &ChatState, facts: &Facts, item: &Queued) -> SteerAvailability {
    steer_gate(&SteerInput {
        run_id: state.run_id.as_deref().filter(|_| state.running),
        turn_text: state.turn_text.as_deref(),
        can_steer: facts.can_steer,
        stopping: state.stopping,
        offline: facts.offline,
        staged: u32::try_from(item.attachments.len()).unwrap_or(u32::MAX),
        text: &item.text,
    })
}

fn queued_view(
    queued: &Queued,
    send: SendState,
    can_send_now: bool,
    problem: Option<String>,
) -> QueuedMessage {
    QueuedMessage {
        command_id: queued.command_id.clone(),
        text: queued.text.clone(),
        attachments: u32::try_from(queued.attachments.len()).unwrap_or(u32::MAX),
        state: send,
        can_send_now,
        resolutions: resolutions_for(send),
        problem,
    }
}

pub fn compose(state: &ChatState, facts: &Facts, text: &str, staged: u32) -> ComposerState {
    let steer = steer_gate(&SteerInput {
        run_id: state.run_id.as_deref().filter(|_| state.running),
        turn_text: state.turn_text.as_deref(),
        can_steer: facts.can_steer,
        stopping: state.stopping,
        offline: facts.offline,
        staged,
        text,
    });
    let has_input = !text.trim().is_empty() || staged > 0;
    let saved_unreadable = state.live.outbox_error.is_some();
    let blocked_reason = state.live.outbox_error.clone().or_else(|| {
        facts
            .offline
            .then(|| "Offline: sending resumes when the server is back.".to_owned())
    });
    let mut queued: Vec<QueuedMessage> = queued_items(state)
        .iter()
        .map(|item| {
            let ready = matches!(
                steer_item_gate(state, facts, item),
                SteerAvailability::Ready { .. }
            );

            queued_view(item, SendState::Queued, ready, None)
        })
        .collect();

    queued.extend(
        state
            .failed
            .iter()
            .map(|item| queued_view(item, SendState::Failed, false, None)),
    );
    queued.extend(state.live.pending.iter().filter_map(|each| {
        let shown = matches!(
            each.state,
            SendState::Unconfirmed | SendState::Rejected | SendState::Checking
        );

        shown.then(|| {
            let item = Queued {
                command_id: each.command.command_id.to_string(),
                text: each.command.text.clone(),
                attachments: each
                    .command
                    .attachments
                    .iter()
                    .map(ToString::to_string)
                    .collect(),
            };

            queued_view(&item, each.state, false, each.reason.clone())
        })
    }));

    ComposerState {
        can_send: has_input && blocked_reason.is_none(),
        blocked_reason,
        saved_unreadable,
        running: state.running,
        offline: facts.offline,
        default_mode: default_mode(state.preferred, facts.awaiting_user && state.running),
        steer,
        stop_run_id: state
            .run_id
            .clone()
            .filter(|_| state.running && !state.stopping),
        stopping: state.stopping,
        queued,
        closing: closing_of(state),
        wait: with_compacting(
            wait_state(&state.rows.rows, state.running),
            state.compacting.is_some(),
        ),
    }
}

/* gone once sent or a run starts */
pub fn closing_of(state: &ChatState) -> Option<ClosingBox> {
    let busy = state.running || !state.queued.is_empty() || !state.live.pending.is_empty();

    if busy {
        return None;
    }

    closing_box(state.live.blocks.ordered())
}
