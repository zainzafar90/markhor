use crate::chat::chat_live_apply::{apply, restored_turn_text};
use crate::chat::chat_live_splice::{pending_row, splice_start};
use std::sync::Arc;

use markhor_contract::block::{Block, BlockKind};
use markhor_contract::event::{Event, EventEnvelope};

use crate::chat::chat_ctx::ChatCtx;
use crate::chat::chat_notifier::ChatChange;
use crate::chat::chat_project::{Env, project};
use crate::chat::chat_state::ChatState;
use crate::ffi::ffi_records_chat::RowBody;

const ALL: [ChatChange; 3] = [ChatChange::Rows, ChatChange::Header, ChatChange::Composer];
const BUFFER_CAP: usize = 4_000;

/* changed tail only; everything before stays untouched */
pub fn reproject(chat: &str, state: &mut ChatState, from: Option<u64>) {
    let streaming = state
        .live
        .blocks
        .last()
        .filter(|last| state.running && matches!(last.kind, BlockKind::AssistantText { .. }))
        .map(|last| last.block_id.0.clone());
    let old = std::mem::replace(&mut state.live.streaming, streaming.clone());
    let mut from = from
        .or_else(|| state.live.blocks.first_ordinal())
        .unwrap_or(0);

    if let Some(old) = old.filter(|old| Some(old) != streaming.as_ref())
        && let Some(block) = state.live.blocks.get(&old)
    {
        from = from.min(block.ordinal);
    }

    let (start, pos) = splice_start(state, from);
    let live = &mut state.live;
    let mut env = Env {
        chat,
        streaming: streaming.as_deref(),
        streams: &mut live.streams,
        retried: &live.retried,
        rows: &mut state.rows,
    };
    let projected = project(live.blocks.ordered_from(start), &mut env);

    for row in &projected {
        row.members.iter().for_each(|member| {
            live.row_of.insert(member.clone(), row.key.clone());
        });
    }

    let mut wanted: Vec<(String, RowBody)> = projected
        .into_iter()
        .map(|row| (row.key, row.body))
        .collect();
    let unseen: Vec<(usize, String)> = state
        .live
        .pending
        .iter()
        .enumerate()
        .map(|(at, each)| (at, each.command.command_id.to_string()))
        .filter(|(_, id)| state.live.blocks.get(&format!("cmd:{id}")).is_none())
        .collect();

    wanted.extend(unseen.iter().map(|(at, id)| pending_row(state, id, *at)));
    state.rows.replace_from(pos, wanted);
}

impl ChatCtx {
    pub fn on_event(self: &Arc<Self>, env: EventEnvelope) {
        if self.fence().is_err() {
            return;
        }

        let mut state = self.lock();

        if !state.live.loaded {
            if state.live.buffer.len() < BUFFER_CAP {
                state.live.buffer.push(env);
            } else {
                state.live.overflowed = true;
            }

            return;
        }

        if state
            .live
            .generation
            .is_some_and(|known| known != env.journal_generation)
        {
            drop(state);
            self.reload();

            return;
        }

        if env.seq <= state.live.seq {
            return;
        }

        state.live.seq = env.seq;

        let low = apply(&mut state, &env);

        if let Some(low) = low {
            reproject(&self.id, &mut state, Some(low));
        }

        let seen = std::mem::take(&mut state.live.held_by_server);

        drop(state);
        self.session.release_seen(&seen);
        self.changed(&ALL);

        if matches!(env.event, Event::RunEnded { .. }) {
            self.save_cache();
        }
    }

    /* page is truth at its seq */
    pub fn install_page(self: &Arc<Self>, page: markhor_contract::block::BlockPage) {
        if self.fence().is_err() {
            return;
        }

        let mut state = self.lock();

        if std::mem::take(&mut state.live.overflowed) {
            state.live.buffer.clear();
            state.live.loading = false;
            drop(state);
            self.reload();

            return;
        }

        let live = &mut state.live;

        live.blocks.clear();
        live.row_of.clear();
        live.streams.clear();
        page.blocks.into_iter().for_each(|block| {
            live.blocks.upsert(block);
        });
        live.seq = page.seq;
        live.generation = Some(page.journal_generation);
        live.next_before = page.next_before;
        live.loaded = true;
        live.loading = false;
        live.failure = None;
        state.running = page.active_run.is_some();
        state.live.prompt_command = page.active_run.as_ref().and_then(|run| run.command_id);
        state.run_id = page.active_run.map(|run| run.run_id.to_string());
        state.turn_text = restored_turn_text(&state);

        let held: Vec<Block> = state.live.blocks.ordered().cloned().collect();

        state.live.held_by_server.extend(
            held.iter()
                .filter(|block| matches!(block.kind, BlockKind::UserText { .. }))
                .filter_map(|block| block.command_id.map(|id| id.to_string())),
        );

        state.live.pending.retain(|each| {
            !held
                .iter()
                .any(|block| block.command_id == Some(each.command.command_id))
        });

        for env in std::mem::take(&mut state.live.buffer) {
            if env.seq > state.live.seq {
                state.live.seq = env.seq;
                apply(&mut state, &env);
            }
        }

        reproject(&self.id, &mut state, None);

        let seen = std::mem::take(&mut state.live.held_by_server);

        drop(state);
        self.session.release_seen(&seen);
        self.changed(&ALL);
        self.save_cache();
    }
}
