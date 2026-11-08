use markhor_contract::ids::{BlockId, CommandId, ConversationId, RunId};
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::command::active::active_run;
use crate::command::receipt::parse_uuid;
use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Turn {
    pub block_id: BlockId,
    pub ordinal: u64,
    pub command_id: CommandId,
    pub run_id: RunId,
    pub text: String,
}

type RawTurn = (String, i64, String, String, String);

const TURN_COLUMNS: &str = "SELECT b.block_id, b.ordinal, q.command_id, q.run_id, b.text
    FROM blocks b
    JOIN command_states q ON q.command_id = b.command_id
    JOIN receipts r ON r.command_id = q.command_id";

/* steers, queued, cancelled, imported messages are not turns */
const TURN_FILTER: &str = "b.conversation_id = ?1 AND b.kind = 'user_text'
    AND b.rewind_id IS NULL AND r.kind = 'queue_next' AND q.run_id IS NOT NULL
    AND q.status IN ('completed', 'failed', 'interrupted', 'dispatch_unknown')";

fn read_turn(row: &Row<'_>) -> rusqlite::Result<RawTurn> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

fn into_turn((block, ordinal, command, run, text): RawTurn) -> Result<Turn, OpError> {
    Ok(Turn {
        block_id: BlockId(block),
        ordinal: to_u64(ordinal)?,
        command_id: CommandId(parse_uuid(&command)?),
        run_id: RunId(parse_uuid(&run)?),
        text,
    })
}

pub fn turn_at(conn: &Connection, chat: ConversationId, block: &BlockId) -> Result<Turn, OpError> {
    let sql = format!("{TURN_COLUMNS} WHERE {TURN_FILTER} AND b.block_id = ?2");
    let found = conn
        .query_row(&sql, params![chat.to_string(), block.0], read_turn)
        .optional()?;

    found
        .map(into_turn)
        .transpose()?
        .ok_or_else(|| OpError::not_found("that message is not a turn that can be rewound to"))
}

pub fn require_fork_turn(conn: &Connection, turn: &Turn) -> Result<(), OpError> {
    let resolved: bool = conn.query_row(
        "SELECT status IN ('completed', 'failed', 'interrupted') FROM command_states WHERE command_id = ?1",
        [turn.command_id.to_string()],
        |row| row.get(0),
    )?;

    if !resolved {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "Resolve this turn's unknown outcome before forking",
        ));
    }

    Ok(())
}

pub fn previous_turn(
    conn: &Connection,
    chat: ConversationId,
    ordinal: u64,
) -> Result<Option<Turn>, OpError> {
    let order = "b.ordinal < ?2 ORDER BY b.ordinal DESC";

    one_turn(conn, order, chat, ordinal)
}

pub fn next_turn(
    conn: &Connection,
    chat: ConversationId,
    ordinal: u64,
) -> Result<Option<Turn>, OpError> {
    one_turn(conn, "b.ordinal > ?2 ORDER BY b.ordinal", chat, ordinal)
}

fn one_turn(
    conn: &Connection,
    order: &str,
    chat: ConversationId,
    ordinal: u64,
) -> Result<Option<Turn>, OpError> {
    let sql = format!("{TURN_COLUMNS} WHERE {TURN_FILTER} AND {order} LIMIT 1");
    let found = conn
        .query_row(&sql, params![chat.to_string(), to_i64(ordinal)?], read_turn)
        .optional()?;

    found.map(into_turn).transpose()
}

/* turns from here on; this one included */
pub fn turns_from(conn: &Connection, chat: ConversationId, ordinal: u64) -> Result<u64, OpError> {
    let sql = format!(
        "SELECT COUNT(*) FROM blocks b
         JOIN command_states q ON q.command_id = b.command_id
         JOIN receipts r ON r.command_id = q.command_id
         WHERE {TURN_FILTER} AND b.ordinal >= ?2"
    );
    let count: i64 = conn.query_row(&sql, params![chat.to_string(), to_i64(ordinal)?], |row| {
        row.get(0)
    })?;

    to_u64(count)
}

/* the client's stale check; the minimap's last ordinal */
pub fn last_shown_ordinal(conn: &Connection, chat: ConversationId) -> Result<u64, OpError> {
    let last: i64 = conn.query_row(
        "SELECT COALESCE(MAX(ordinal), 0) FROM blocks
         WHERE conversation_id = ?1 AND kind = 'user_text' AND rewind_id IS NULL",
        params![chat.to_string()],
        |row| row.get(0),
    )?;

    to_u64(last)
}

pub fn refuse_if_running(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    if active_run(conn, chat)?.is_some() {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "Stop the run first",
        ));
    }

    Ok(())
}

/* imported or forked chats carry unshown history */
pub fn carries_history(conn: &Connection, chat: ConversationId) -> Result<bool, OpError> {
    let carries = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM imported_sessions WHERE conversation_id = ?1)
             OR EXISTS (SELECT 1 FROM forks WHERE conversation_id = ?1)",
        params![chat.to_string()],
        |row| row.get(0),
    )?;

    Ok(carries)
}

pub fn native_turn_ref(conn: &Connection, run: RunId) -> Result<Option<String>, OpError> {
    Ok(conn
        .query_row(
            "SELECT turn_ref FROM run_native_turns WHERE run_id = ?1",
            params![run.to_string()],
            |row| row.get(0),
        )
        .optional()?)
}

/* runs with no stored ref are skipped */
pub fn native_turn_refs(conn: &Connection, runs: &[RunId]) -> Result<Vec<String>, OpError> {
    let mut refs = Vec::new();

    for run in runs {
        refs.extend(native_turn_ref(conn, *run)?);
    }

    Ok(refs)
}
