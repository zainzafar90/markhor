use markhor_contract::block::{Block, BlockKind};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, EventEnvelope};

use crate::chat::chat_compacting::next_compacting;
use crate::chat::chat_fold::fold_event;
use crate::chat::chat_state::ChatState;

pub fn percent(used: u64, window: Option<u64>) -> Option<u8> {
    let window = window.filter(|window| *window > 0)?;

    u8::try_from((used.saturating_mul(100) / window).min(100)).ok()
}

pub fn apply(state: &mut ChatState, env: &EventEnvelope) -> Option<u64> {
    let run = env.run_id.map(|run| run.to_string());

    state.compacting = next_compacting(state.compacting, &env.event);

    match &env.event {
        Event::RunStarted { .. } => {
            state.running = true;
            state.stopping = false;
            state.run_id = run;
            state.turn_text = turn_text(state, env);
        }
        /* one run per chat; any end idles */
        Event::RunEnded { .. } => {
            state.running = false;
            state.stopping = false;
            state.run_id = None;
        }
        Event::RunContext(fill) => state.context = percent(fill.used_tokens, fill.window_tokens),
        _ => {}
    }

    if let Some(low) = grown(state, env) {
        learn_turn(state);

        return Some(low);
    }

    let changed = fold_event(env, &state.live.blocks);
    let low = state.live.blocks.upsert_batch(changed.clone());

    for block in &changed {
        settle(state, block);
    }

    learn_turn(state);

    low
}

/* a token appends without copying the message */
fn grown(state: &mut ChatState, env: &EventEnvelope) -> Option<u64> {
    let (id, text, reasoning) = match &env.event {
        Event::RunText { block_id, text } => (block_id, text, false),
        Event::RunReasoning { block_id, text } => (block_id, text, true),
        _ => return None,
    };

    state.live.blocks.append_text(&id.0, text, reasoning)
}

pub fn turn_text(state: &ChatState, env: &EventEnvelope) -> Option<String> {
    let id = markhor_contract::block::user_block_id(env.command_id?);

    match &state.live.blocks.get(&id.0)?.kind {
        BlockKind::UserText { text, .. } => Some(text.clone()),
        _ => None,
    }
}

/* its own message, else the last running one */
pub fn restored_turn_text(state: &ChatState) -> Option<String> {
    let run = state.run_id.as_deref();
    let running = |block: &&Block| match &block.kind {
        BlockKind::UserText { status, .. } => *status == CommandStatus::Running,
        _ => false,
    };
    let own = |block: &&Block| block.run_id.map(|id| id.to_string()).as_deref() == run;
    let found = {
        let blocks = state.live.blocks.ordered();
        let mut users = blocks.filter(|block| matches!(block.kind, BlockKind::UserText { .. }));
        let all: Vec<&Block> = users.by_ref().collect();

        all.iter()
            .rev()
            .find(|block| own(block))
            .or_else(|| all.iter().rev().find(|block| running(block)))
            .copied()
    };

    match found.map(|block| &block.kind) {
        Some(BlockKind::UserText { text, .. }) => Some(text.clone()),
        _ => None,
    }
}

/* a late-arriving prompt still settles it */
pub fn learn_turn(state: &mut ChatState) {
    if state.running && state.turn_text.is_none() {
        state.turn_text = restored_turn_text(state);
    }
}

/* the server has it; the local copy retires */
pub fn settle(state: &mut ChatState, block: &Block) {
    if matches!(block.kind, BlockKind::UserText { .. })
        && let Some(command) = block.command_id
    {
        state
            .live
            .pending
            .retain(|each| each.command.command_id != command);
        state.live.held_by_server.push(command.to_string());
    }
}

/* pending rows sit after every block */
pub fn state_low(state: &ChatState) -> Option<u64> {
    state.live.blocks.last().map(|block| block.ordinal)
}

#[cfg(test)]
#[path = "chat-run-state-tests.rs"]
mod run_state_tests;
