use std::path::PathBuf;

use markhor_contract::handoff::AgentSwitched;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{BlockId, ConversationId, NativeSessionId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::session_cut::StoredCut;
use rusqlite::{Connection, params};

use crate::account::spawn::config_dir;
use crate::account::store::stored_account;
use crate::command::receipt::parse_harness;
use crate::handoff::rewind::{Back, back_to};
use crate::handoff::rewind_floor::divider_floor;
use crate::handoff::run_session::session_of_run;
use crate::op_error::OpError;
use crate::rewind::cut::read_cut;
use crate::rewind::turns::{
    Turn, carries_history, last_shown_ordinal, native_turn_ref, previous_turn, turn_at, turns_from,
};

pub struct Facts {
    pub turn: Turn,
    pub turns: u64,
    pub previous_ref: Option<String>,
    pub turn_ref: Option<String>,
    pub first_turn: bool,
    pub harness: Harness,
    pub cwd: String,
    /* the account's config folder; none: the Default account */
    pub config_dir: Option<PathBuf>,
    pub session: Option<NativeSessionId>,
    pub pending: Option<StoredCut>,
    pub last_shown: u64,
    pub back: Back,
    pub floor: u64,
}

pub fn read_facts(
    conn: &Connection,
    chat: ConversationId,
    block: &BlockId,
) -> Result<Facts, OpError> {
    let turn = turn_at(conn, chat, block)?;
    let previous = previous_turn(conn, chat, turn.ordinal)?;

    let previous_ref = previous
        .as_ref()
        .map(|turn| native_turn_ref(conn, turn.run_id))
        .transpose()?
        .flatten();

    let turn_ref = native_turn_ref(conn, turn.run_id)?;
    let first_turn = previous.is_none() && !carries_history(conn, chat)?;
    let floor = divider_floor(conn, chat, turn.run_id, turn.ordinal)?;
    let back = back_to(conn, chat, previous.as_ref(), floor)?;

    let (harness, cwd, resume, account): (String, String, Option<String>, Option<String>) = conn
        .query_row(
            "SELECT harness, cwd, resume_session_id, account_id FROM conversations
             WHERE conversation_id = ?1",
            params![chat.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )?;

    let ran_in = session_of_run(conn, turn.run_id)?.map(|id| id.0);
    let (harness, resume, account) = match &back {
        Back::To { switched, .. } => (
            switched.agent.harness,
            switched
                .session
                .resume_session_id
                .as_ref()
                .map(|id| id.0.clone()),
            switched.agent.account,
        ),
        _ => (
            parse_harness(&harness)?,
            ran_in.or(resume),
            stored_account(account)?,
        ),
    };

    Ok(Facts {
        turns: turns_from(conn, chat, turn.ordinal)?,
        turn,
        previous_ref,
        turn_ref,
        first_turn,
        harness,
        cwd,
        config_dir: config_dir(conn, account)?,
        session: resume.map(NativeSessionId),
        pending: read_cut(conn, chat)?,
        last_shown: last_shown_ordinal(conn, chat)?,
        back,
        floor,
    })
}

impl Facts {
    pub fn switch_back(&self) -> Option<Box<AgentSwitched>> {
        match &self.back {
            Back::To { switched, .. } => Some(switched.clone()),
            Back::Stay | Back::Blocked(_) => None,
        }
    }
}

pub fn stale(facts: &Facts, expected: u64) -> Result<(), OpError> {
    if facts.last_shown == expected {
        return Ok(());
    }

    Err(OpError::rejected(
        ErrorCode::RewindStale,
        "This chat changed. Select a message to rewind again.",
    ))
}
