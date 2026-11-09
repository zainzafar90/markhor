use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::rewind::{Forked, Rewound};
use rusqlite::Connection;
use uuid::Uuid;

use crate::op_error::OpError;
use crate::rebuild::blocks::EventRow;
use crate::rewind::apply::apply_rewound;
use crate::rewind::fork::apply_forked;
use crate::rewind::interrupted::store_interrupted;
use crate::rewind::native::store_native_turn;
use crate::rewind::rows::find_rewind;
use crate::rewind::undo::apply_undone;

/* the tables a journal replay recreates */
pub const REWIND_RESET: &str = "
DELETE FROM rewinds;
DELETE FROM run_native_turns;
DELETE FROM forks;
UPDATE conversations SET cut = NULL;
";

pub fn replay_rewound(
    conn: &Connection,
    chat: ConversationId,
    rewound: &Rewound,
    at: &str,
) -> Result<(), OpError> {
    apply_rewound(conn, chat, rewound, at)
}

pub fn replay_undone(conn: &Connection, rewind_id: Uuid) -> Result<(), OpError> {
    let row = find_rewind(conn, rewind_id)?.ok_or_else(|| {
        OpError::Persistence(format!(
            "journal undoes rewind {rewind_id}, which never happened"
        ))
    })?;

    apply_undone(conn, &row)
}

pub fn replay_forked(
    conn: &Connection,
    chat: ConversationId,
    forked: &Forked,
    at: &str,
) -> Result<(), OpError> {
    apply_forked(conn, chat, forked, at).map(|_| ())
}

/* rebuild calls it in journal order */
pub fn replay_rewind_event(conn: &Connection, row: &EventRow, event: Event) -> Result<(), OpError> {
    let chat = row.conversation_id;

    match event {
        Event::ConversationRewound(rewound) => replay_rewound(conn, chat, &rewound, &row.at),
        Event::ConversationRewindUndone { rewind_id } => replay_undone(conn, rewind_id),
        Event::ConversationRewindInterrupted { .. } => store_interrupted(conn, chat, row.seq),
        Event::ConversationForked(forked) => replay_forked(conn, chat, &forked, &row.at),
        Event::RunNativeTurn { turn_ref } => store_native_turn(conn, chat, row.run()?, &turn_ref),
        _ => Ok(()),
    }
}
