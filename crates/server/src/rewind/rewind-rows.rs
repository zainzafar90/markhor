use markhor_contract::handoff::AgentSwitched;
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::rewind::{RewindState, Rewound};
use markhor_contract::session_cut::StoredCut;
use rusqlite::{Connection, OptionalExtension, params};
use uuid::Uuid;

use crate::command::receipt::parse_uuid;
use crate::handoff::key::AgentKey;
use crate::handoff::rewind_apply::keys_from_json;
use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;

#[derive(Debug, Clone)]
pub struct RewindRow {
    pub rewind_id: Uuid,
    pub conversation_id: ConversationId,
    pub drops_run: RunId,
    pub from_ordinal: u64,
    pub turns: u64,
    pub restore_id: Option<Uuid>,
    pub files_restored: u64,
    pub prior_cut: Option<StoredCut>,
    pub prior_agent: Option<AgentSwitched>,
    pub stale_keys: Vec<AgentKey>,
    pub state: String,
}

const COLUMNS: &str = "rewind_id, conversation_id, drops_run, from_ordinal, turns, restore_id,
    files_restored, prior_cut, state, prior_agent, stale_keys";

type Raw = (
    String,
    String,
    String,
    i64,
    i64,
    Option<String>,
    i64,
    Option<String>,
    String,
    Option<String>,
    Option<String>,
);

fn read_raw(row: &rusqlite::Row<'_>) -> rusqlite::Result<Raw> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
        row.get(5)?,
        row.get(6)?,
        row.get(7)?,
        row.get(8)?,
        row.get(9)?,
        row.get(10)?,
    ))
}

fn into_row(raw: Raw) -> Result<RewindRow, OpError> {
    Ok(RewindRow {
        rewind_id: parse_uuid(&raw.0)?,
        conversation_id: ConversationId(parse_uuid(&raw.1)?),
        drops_run: RunId(parse_uuid(&raw.2)?),
        from_ordinal: to_u64(raw.3)?,
        turns: to_u64(raw.4)?,
        restore_id: raw.5.as_deref().map(parse_uuid).transpose()?,
        files_restored: to_u64(raw.6)?,
        prior_cut: raw.7.as_deref().map(serde_json::from_str).transpose()?,
        prior_agent: raw.9.as_deref().map(serde_json::from_str).transpose()?,
        stale_keys: keys_from_json(raw.10.as_deref())?,
        state: raw.8,
    })
}

pub fn find_rewind(conn: &Connection, rewind_id: Uuid) -> Result<Option<RewindRow>, OpError> {
    let sql = format!("SELECT {COLUMNS} FROM rewinds WHERE rewind_id = ?1");
    let raw = conn
        .query_row(&sql, params![rewind_id.to_string()], read_raw)
        .optional()?;

    raw.map(into_row).transpose()
}

/* the newest rewind that can still be undone */
pub fn latest_active(
    conn: &Connection,
    chat: ConversationId,
) -> Result<Option<RewindRow>, OpError> {
    let sql = format!(
        "SELECT {COLUMNS} FROM rewinds WHERE conversation_id = ?1 AND state = 'active'
         ORDER BY created_at DESC, rowid DESC LIMIT 1"
    );
    let raw = conn
        .query_row(&sql, params![chat.to_string()], read_raw)
        .optional()?;

    raw.map(into_row).transpose()
}

pub fn insert_rewind(
    conn: &Connection,
    chat: ConversationId,
    rewound: &Rewound,
    prior_cut: Option<&StoredCut>,
    at: &str,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO rewinds (rewind_id, conversation_id, drops_run, from_ordinal, turns,
             restore_id, files_restored, prior_cut, state, created_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, 'active', ?9)",
        params![
            rewound.rewind_id.to_string(),
            chat.to_string(),
            rewound.drops_run.to_string(),
            to_i64(rewound.from_ordinal)?,
            to_i64(rewound.turns)?,
            rewound.restore_id.map(|id| id.to_string()),
            to_i64(rewound.files_restored)?,
            prior_cut.map(serde_json::to_string).transpose()?,
            at
        ],
    )?;

    Ok(())
}

pub fn set_state(conn: &Connection, rewind_id: Uuid, state: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE rewinds SET state = ?2 WHERE rewind_id = ?1",
        params![rewind_id.to_string(), state],
    )?;

    Ok(())
}

pub fn state_of(row: &RewindRow) -> RewindState {
    RewindState {
        rewind_id: row.rewind_id,
        from_ordinal: row.from_ordinal,
        turns: row.turns,
        files_restored: row.files_restored,
        undoable: row.state == "active",
    }
}

/* the dropped turn's own words, for the composer */
pub fn turn_text(conn: &Connection, run: RunId) -> Result<String, OpError> {
    let text: Option<String> = conn
        .query_row(
            "SELECT b.text FROM command_states q
             JOIN blocks b ON b.block_id = 'cmd:' || q.command_id
             WHERE q.run_id = ?1",
            params![run.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(text.unwrap_or_default())
}
