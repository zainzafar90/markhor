use std::path::Path;

use markhor_contract::event::EventEnvelope;
use rusqlite::{Connection, TransactionBehavior};

use crate::handoff::replay::HANDOFF_RESET;
use crate::op_error::OpError;
use crate::rebuild::event::replay_event;
use crate::rebuild::state::apply_dispatches;
use crate::rebuild::workspace::WORKSPACE_RESET;
use crate::rewind::replay::REWIND_RESET;
use crate::store::lock::lock_data_dir;
use crate::store::open::{DATABASE_FILE, open_writer, validate_existing};
use crate::transfer::replay::MOVES_RESET;

/* everything a journal replay recreates */
const RESET: &str = "
DELETE FROM block_search;
DELETE FROM blocks;
DELETE FROM command_states;
DELETE FROM usage_checkpoints;
DELETE FROM usage_limits;
DELETE FROM account_limits;
DELETE FROM native_session_owners;
DELETE FROM imported_sessions;
DELETE FROM todo_lists;
DELETE FROM message_bookmarks;
UPDATE conversations SET revision = 0, next_queue_position = 1, next_ordinal = 1,
    queue_paused_reason = NULL, resume_session_id = NULL, retire_session = 0,
    last_run_end_seq = NULL;
";

#[derive(Debug)]
pub struct RebuildReport {
    pub events: usize,
    pub blocks: i64,
    pub commands: i64,
}

/* offline: the folder lock keeps servers out */
pub fn rebuild_projections(data_dir: &Path) -> Result<RebuildReport, String> {
    let path = data_dir.join(DATABASE_FILE);

    if !path.is_file() {
        return Err(format!("no markhor database at {}", path.display()));
    }

    let _lock = lock_data_dir(data_dir)
        .map_err(|error| format!("{error}; stop that server before rebuilding"))?;

    validate_existing(&path).map_err(|error| error.to_string())?;

    let (mut conn, _) = open_writer(&path).map_err(|error| error.to_string())?;

    rebuild(&mut conn).map_err(|error| format!("rebuild failed; nothing changed: {error}"))
}

fn rebuild(conn: &mut Connection) -> Result<RebuildReport, OpError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;

    tx.execute_batch(RESET)?;
    tx.execute_batch(WORKSPACE_RESET)?;
    tx.execute_batch(REWIND_RESET)?;
    tx.execute_batch(HANDOFF_RESET)?;
    tx.execute_batch(MOVES_RESET)?;

    let events = replay_journal(&tx)?;

    apply_dispatches(&tx)?;

    let blocks = tx.query_row("SELECT COUNT(*) FROM blocks", [], |row| row.get(0))?;
    let commands = tx.query_row("SELECT COUNT(*) FROM command_states", [], |row| row.get(0))?;

    tx.commit()?;

    Ok(RebuildReport {
        events,
        blocks,
        commands,
    })
}

fn replay_journal(conn: &Connection) -> Result<usize, OpError> {
    let mut statement = conn.prepare("SELECT envelope FROM journal ORDER BY seq")?;
    let mut rows = statement.query([])?;
    let mut events = 0;

    while let Some(row) = rows.next()? {
        let text: String = row.get(0)?;
        let envelope: EventEnvelope = serde_json::from_str(&text)?;

        replay_event(conn, envelope)?;
        events += 1;
    }

    Ok(events)
}
