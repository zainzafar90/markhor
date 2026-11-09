use markhor_contract::adapter::{CutError, SessionCut, TailQuery};
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use rusqlite::{Connection, params};

use crate::command::receipt::parse_uuid;
use crate::journal::append::to_i64;
use crate::op_error::OpError;
use crate::rewind::fork_cut::Source;
use crate::rewind::service::Rewinds;
use markhor_contract::reply::ErrorCode;

/* every later run, rewound or not, any agent */
pub fn later_run_ids(
    conn: &Connection,
    chat: ConversationId,
    after_ordinal: u64,
) -> Result<Vec<RunId>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT q.run_id FROM blocks b
         JOIN command_states q ON q.command_id = b.command_id
         WHERE b.conversation_id = ?1 AND b.kind = 'user_text' AND b.ordinal > ?2
           AND q.run_id IS NOT NULL
         ORDER BY b.ordinal",
    )?;
    let rows = statement.query_map(params![chat.to_string(), to_i64(after_ordinal)?], |row| {
        row.get::<_, String>(0)
    })?;
    let mut runs = Vec::new();

    for row in rows {
        runs.push(RunId(parse_uuid(&row?)?));
    }

    Ok(runs)
}

/* agent's last point of turn, or why none */
pub async fn resolve_tail(
    rewinds: &Rewinds,
    source: &Source,
    session: markhor_contract::ids::NativeSessionId,
) -> Result<String, String> {
    let facts = &source.facts;
    let adapter = rewinds
        .adapters
        .get(facts.harness)
        .cloned()
        .ok_or("this agent is not enabled on the server")?;
    let query = TailQuery {
        cwd: facts.cwd.clone(),
        native_session_id: session,
        run_id: facts.turn.run_id,
        later_runs: source.later_runs.clone(),
        kept_ref: source.kept_ref.clone(),
        later_refs: source.later_refs.clone(),
        config_dir: facts.config_dir.clone(),
    };
    let found = tokio::task::spawn_blocking(move || adapter.resolve_tail(query)).await;

    found
        .map_err(|join| format!("the tail check failed: {join}"))?
        .map_err(|error: CutError| error.to_string())
}

/* a cut with nothing dropped, held at the kept turn's end */
pub async fn tail_pin(
    rewinds: &Rewinds,
    source: &Source,
    session: &NativeSessionId,
    new_session_id: NativeSessionId,
) -> Result<SessionCut, OpError> {
    let tail = resolve_tail(rewinds, source, session.clone())
        .await
        .map_err(|why| OpError::rejected(ErrorCode::Unsupported, why))?;

    Ok(SessionCut {
        drops_run: None,
        keep_until: Some(tail),
        new_session_id,
        single: false,
    })
}
