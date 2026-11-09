use markhor_contract::adapter::{CutQuery, SessionCut};
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::session_cut::StoredCut;

use rusqlite::{Connection, params};

use crate::account::spawn::config_dir;
use crate::handoff::rewind::{TurnAgent, agent_of_run};
use crate::handoff::rewind_fork::later_runs_of;
use crate::handoff::run_session::session_of_run;
use crate::handoff::sessions::find_entry;
use crate::handoff::state::read_agent;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::rewind::fork_tail::{later_run_ids, resolve_tail};
use crate::rewind::plan::{Facts, read_facts};
use crate::rewind::service::Rewinds;
use crate::rewind::turns::{
    native_turn_ref, native_turn_refs, next_turn, refuse_if_running, require_fork_turn,
};
use crate::search::read::ensure_conversation;
use markhor_contract::rewind::ForkRequest;

pub struct Source {
    pub facts: Facts,
    pub agent: Option<TurnAgent>,
    pub title: String,
    pub next_run: Option<RunId>,
    /* the next turn is the last one */
    pub only_next: bool,
    /* the last source block the copy takes */
    pub up_to: u64,
    pub kept_ref: Option<String>,
    pub next_ref: Option<String>,
    pub later_refs: Vec<String>,
    /* every later run, hidden or not */
    pub later_runs: Vec<RunId>,
}

pub fn read_source(
    conn: &Connection,
    chat: ConversationId,
    request: &ForkRequest,
) -> Result<Source, OpError> {
    ensure_conversation(conn, chat)?;
    refuse_if_running(conn, chat)?;

    let mut facts = read_facts(conn, chat, &request.block_id)?;

    require_fork_turn(conn, &facts.turn)?;

    let current = read_agent(conn, chat)?;
    let turn_agent = agent_of_run(conn, facts.turn.run_id, &current)?;
    let foreign = turn_agent.key != current.key || current.pending.is_some();
    let ran_in = session_of_run(conn, facts.turn.run_id)?;

    if foreign {
        let entry = find_entry(conn, chat, &turn_agent.key)?
            .ok_or_else(|| unsupported("that agent's session is gone"))?;

        facts.harness = turn_agent.key.harness;
        facts.session = Some(ran_in.clone().unwrap_or(entry.native_session_id));
        facts.pending = None;
    } else if facts.pending.is_none() && ran_in.is_some() {
        facts.session = ran_in.clone();
    }

    facts.config_dir = config_dir(conn, turn_agent.key.account)?;

    let in_session = ran_in.filter(|_| facts.pending.is_none());
    let later = later_runs_of(
        conn,
        chat,
        facts.turn.ordinal,
        (&turn_agent.key, in_session.as_ref()),
    )?;

    let next = next_turn(conn, chat, facts.turn.ordinal)?;
    let (title, last): (String, i64) = conn.query_row(
        "SELECT title, next_ordinal - 1 FROM conversations WHERE conversation_id = ?1",
        params![chat.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;
    let up_to = match &next {
        Some(turn) => turn.ordinal - 1,
        None => to_u64(last)?,
    };

    let later_runs = later_run_ids(conn, chat, facts.turn.ordinal)?;

    Ok(Source {
        title,
        only_next: later.len() == 1,
        next_run: later.first().copied(),
        agent: foreign.then_some(turn_agent),
        up_to,
        kept_ref: native_turn_ref(conn, facts.turn.run_id)?,
        next_ref: later
            .first()
            .map(|run| native_turn_ref(conn, *run))
            .transpose()?
            .flatten(),
        later_refs: native_turn_refs(conn, &later_runs)?,
        later_runs,
        facts,
    })
}

fn unsupported(why: impl Into<String>) -> OpError {
    OpError::rejected(ErrorCode::Unsupported, why)
}

/* error here means agent cannot fork natively */
pub async fn fork_cut(rewinds: &Rewinds, source: &Source) -> Result<StoredCut, OpError> {
    let facts = &source.facts;
    let adapter = rewinds
        .adapters
        .get(facts.harness)
        .cloned()
        .ok_or_else(|| unsupported("this agent is not enabled on the server"))?;

    if !adapter.capabilities().fork {
        return Err(unsupported(format!(
            "{} cannot fork a chat yet",
            facts.harness.as_str()
        )));
    }

    if matches!(facts.pending, Some(StoredCut::Fresh { .. })) {
        return Ok(StoredCut::Fresh {
            new_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        });
    }

    let session = match &facts.pending {
        Some(StoredCut::Fork {
            source_session_id, ..
        }) => Some(source_session_id.clone()),
        _ => facts.session.clone(),
    };
    let session = session.ok_or_else(|| unsupported("this chat has no agent session yet"))?;
    let new_session_id = NativeSessionId(uuid::Uuid::now_v7().to_string());
    let cut = match (source.next_run, facts.pending.as_ref()) {
        (Some(drops_run), _) => {
            let query = CutQuery {
                cwd: facts.cwd.clone(),
                native_session_id: session.clone(),
                drops_run,
                kept_ref: source.kept_ref.clone(),
                dropped_ref: source.next_ref.clone(),
                kept_run: Some(facts.turn.run_id),
                later_runs: source.later_runs.clone(),
                later_refs: source.later_refs.clone(),
                config_dir: facts.config_dir.clone(),
            };
            let found = tokio::task::spawn_blocking(move || adapter.resolve_cut(query)).await;
            let keep_until = found
                .map_err(|join| unsupported(format!("the cut check failed: {join}")))?
                .map_err(|error| unsupported(error.to_string()))?;

            SessionCut {
                drops_run: Some(drops_run),
                keep_until,
                new_session_id,
                single: source.only_next,
            }
        }
        (None, Some(StoredCut::Fork { cut, .. })) => SessionCut {
            new_session_id,
            ..cut.clone()
        },
        (None, _) => {
            let tail = resolve_tail(rewinds, source, session.clone())
                .await
                .map_err(unsupported)?;

            SessionCut {
                drops_run: None,
                keep_until: Some(tail),
                new_session_id,
                single: false,
            }
        }
    };

    Ok(StoredCut::Fork {
        source_session_id: session,
        cut,
    })
}
