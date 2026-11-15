use crate::ffi::ffi_records_chat::{ChatRow, RowBody, SendState};

/* changes every 2.8 s; shared list */
pub const WORD_MS: u64 = 2800;
pub const WORDS: [&str; 12] = [
    "Brewing",
    "Tinkering",
    "Spelunking",
    "Percolating",
    "Foraging",
    "Whittling",
    "Simmering",
    "Untangling",
    "Conjuring",
    "Rummaging",
    "Distilling",
    "Sketching",
];

/* thinking ends after this idle time */
pub const THINK_IDLE_MS: u64 = 1500;

/* the status line under the newest content */
#[derive(Debug, Clone, PartialEq, Eq, uniffi::Enum)]
pub enum WaitState {
    None,
    Queued,
    /* running; no thought is latest */
    Word { turn: String },
    /* running; a thought is latest */
    Thinking { turn: String, size: u64 },
    /* running; the agent is compacting its context */
    Compacting { turn: String },
}

fn turn_of(row: &ChatRow) -> String {
    match &row.body {
        RowBody::User {
            command_id: Some(id),
            ..
        } => id.clone(),
        _ => row.key.clone(),
    }
}

/* none unless a turn is queued or running */
pub fn wait_state(rows: &[ChatRow], running: bool) -> WaitState {
    let Some(at) = rows
        .iter()
        .rposition(|row| matches!(row.body, RowBody::User { .. }))
    else {
        return WaitState::None;
    };
    let RowBody::User { state, .. } = &rows[at].body else {
        return WaitState::None;
    };

    match state {
        SendState::Sending | SendState::Queued => WaitState::Queued,
        SendState::Sent | SendState::Steering if running => {
            let turn = turn_of(&rows[at]);

            match rows.last().map(|row| &row.body) {
                Some(RowBody::Reasoning { text, .. }) => WaitState::Thinking {
                    turn,
                    size: text.len() as u64,
                },
                _ => WaitState::Word { turn },
            }
        }
        _ => WaitState::None,
    }
}

/* FNV-1a: clients start on the same word */
fn start_of(turn: &str) -> usize {
    let hash = turn.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |hash, byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    });

    (hash % WORDS.len() as u64) as usize
}

/* a still "Working…" when motion is off */
#[uniffi::export]
pub fn wait_word(turn: String, elapsed_ms: u64, reduce_motion: bool) -> String {
    if reduce_motion {
        return "Working\u{2026}".to_owned();
    }

    let step = (elapsed_ms / WORD_MS) as usize;

    format!("{}\u{2026}", WORDS[(start_of(&turn) + step) % WORDS.len()])
}

/* muted forms for a thought */
#[uniffi::export]
pub fn thinking_line(elapsed_s: u64, thought_s: u64, idle_ms: u64) -> String {
    if idle_ms < THINK_IDLE_MS {
        format!("{elapsed_s}s \u{00B7} thinking\u{2026}")
    } else {
        format!("{elapsed_s}s \u{00B7} thought for {}s", thought_s.max(1))
    }
}

#[cfg(test)]
#[path = "chat-wait-tests.rs"]
mod tests;
