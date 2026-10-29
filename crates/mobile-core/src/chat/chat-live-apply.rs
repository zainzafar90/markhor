use zenro_contract::block::{Block, BlockKind};
use zenro_contract::event::{Event, EventEnvelope};

use crate::chat::chat_fold::fold_event;
use crate::chat::chat_state::ChatState;

pub fn percent(used: u64, window: Option<u64>) -> Option<u8> {
    let window = window.filter(|window| *window > 0)?;

    u8::try_from((used.saturating_mul(100) / window).min(100)).ok()
}

/* folds one event into the blocks; returns the lowest ordinal it touched */
pub fn apply(state: &mut ChatState, env: &EventEnvelope) -> Option<u64> {
    let run = env.run_id.map(|run| run.to_string());

    match &env.event {
        Event::RunStarted { .. } => {
            state.running = true;
            state.stopping = false;
            state.run_id = run;
            state.turn_text = turn_text(state, env).unwrap_or_default();
        }
        Event::RunEnded { .. } if state.run_id == run => {
            state.running = false;
            state.stopping = false;
            state.run_id = None;
        }
        Event::RunContext(fill) => state.context = percent(fill.used_tokens, fill.window_tokens),
        _ => {}
    }

    let changed = fold_event(env, &state.live.blocks);
    let mut low: Option<u64> = None;

    for block in changed {
        let ordinal = block.ordinal;
        let old = state.live.blocks.upsert(block.clone());

        low = Some(
            low.unwrap_or(u64::MAX)
                .min(ordinal)
                .min(old.unwrap_or(u64::MAX)),
        );
        settle(state, &block);
    }

    low
}

pub fn turn_text(state: &ChatState, env: &EventEnvelope) -> Option<String> {
    let id = zenro_contract::block::user_block_id(env.command_id?);

    match &state.live.blocks.get(&id.0)?.kind {
        BlockKind::UserText { text, .. } => Some(text.clone()),
        _ => None,
    }
}

/* the server has the message now, so the local copy retires */
pub fn settle(state: &mut ChatState, block: &Block) {
    if matches!(block.kind, BlockKind::UserText { .. })
        && let Some(command) = block.command_id
    {
        state
            .live
            .pending
            .retain(|each| each.command.command_id != command);
    }
}

/* pending rows sit after every block */
pub fn state_low(state: &ChatState) -> Option<u64> {
    state.live.blocks.last().map(|block| block.ordinal)
}
