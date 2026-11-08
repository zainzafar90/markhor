use std::path::PathBuf;

use markhor_contract::adapter::{CutError, CutQuery, SessionCut};
use markhor_contract::handoff::AgentSwitched;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{BlockId, ConversationId, NativeSessionId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::session_cut::StoredCut;
use rusqlite::{Connection, params};

use crate::account::spawn::config_dir;
use crate::account::store::stored_account;
use crate::command::receipt::parse_harness;
use crate::handoff::rewind::{Back, back_to, divider_floor};
use crate::handoff::run_session::session_of_run;
use crate::op_error::OpError;
use crate::rewind::cut::read_cut;
use crate::rewind::service::Rewinds;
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

pub enum CutPlan {
    Ready(StoredCut),
    Untouched,
    Unavailable(String),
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

/* the session the shown turns live in now */
fn source_session(facts: &Facts) -> Option<NativeSessionId> {
    if matches!(facts.back, Back::To { .. }) {
        return facts.session.clone();
    }

    match &facts.pending {
        Some(StoredCut::Fork {
            source_session_id, ..
        }) => Some(source_session_id.clone()),
        _ => facts.session.clone(),
    }
}

fn fresh_session() -> NativeSessionId {
    NativeSessionId(uuid::Uuid::now_v7().to_string())
}

pub async fn plan_cut(rewinds: &Rewinds, facts: &Facts) -> CutPlan {
    if let Back::Blocked(reason) = &facts.back {
        return CutPlan::Unavailable(reason.clone());
    }

    if matches!(facts.back, Back::To { unseen: true, .. }) && facts.pending.is_none() {
        return CutPlan::Untouched;
    }

    if facts.first_turn {
        return CutPlan::Ready(StoredCut::Fresh {
            new_session_id: fresh_session(),
        });
    }

    let Some(adapter) = rewinds.adapters.get(facts.harness).cloned() else {
        return CutPlan::Unavailable("this agent is not enabled on the server".to_owned());
    };

    if !adapter.capabilities().fork {
        let name = facts.harness.as_str();

        return CutPlan::Unavailable(format!("{name} cannot rewind a chat yet"));
    }

    let Some(source) = source_session(facts) else {
        return CutPlan::Unavailable("this chat has no agent session yet".to_owned());
    };

    let query = CutQuery {
        cwd: facts.cwd.clone(),
        native_session_id: source.clone(),
        drops_run: facts.turn.run_id,
        kept_ref: facts.previous_ref.clone(),
        dropped_ref: facts.turn_ref.clone(),
        config_dir: facts.config_dir.clone(),
    };

    let resolved = tokio::task::spawn_blocking(move || adapter.resolve_cut(query)).await;

    match resolved {
        Ok(Ok(keep_until)) => CutPlan::Ready(StoredCut::Fork {
            source_session_id: source,
            cut: SessionCut {
                drops_run: Some(facts.turn.run_id),
                keep_until,
                new_session_id: fresh_session(),
                single: facts.turns == 1,
            },
        }),
        Ok(Err(error)) => CutPlan::Unavailable(cut_reason(&error)),
        Err(join) => CutPlan::Unavailable(format!("the cut check failed: {join}")),
    }
}

fn cut_reason(error: &CutError) -> String {
    error.to_string()
}
