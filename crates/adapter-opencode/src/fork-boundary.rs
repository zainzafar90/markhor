/* ported from T3 Code (MIT): packages/provider-opencode/src/server/v2/adapter.ts (forkThread boundary) */
use std::time::Duration;

use markhor_contract::adapter::{CutError, SessionCut, TailQuery};
use markhor_contract::ids::RunId;
use serde_json::Value;

use crate::prompt_id::prompt_message_id;
use crate::server::Starting;
use crate::session_api::{SessionApi, SessionInfo};

fn id_of(message: &Value) -> Option<&str> {
    message.get("id").and_then(Value::as_str)
}

pub fn position(messages: &[Value], id: &str) -> Option<usize> {
    messages
        .iter()
        .position(|message| id_of(message) == Some(id))
}

/* unknown id may copy later turns */
pub fn require_sent(messages: &[Value], prompt: &str) -> Result<(), String> {
    position(messages, prompt).map(|_| ()).ok_or_else(|| {
        "the turn to cut at never reached OpenCode, so it cannot be forked there".to_owned()
    })
}

/* history order, not id order */
pub fn successor(messages: &[Value], pin: &str) -> Result<Option<String>, String> {
    let at = position(messages, pin)
        .ok_or("the fork point is no longer in OpenCode's history for the source chat")?;

    Ok(messages.get(at + 1).and_then(id_of).map(str::to_owned))
}

/* before the next run's prompt, else the newest */
pub fn turn_tail(messages: &[Value], prompt: &str, later: &[String]) -> Result<String, String> {
    let start = position(messages, prompt).ok_or("that turn is not in OpenCode's history")?;
    let end = messages
        .iter()
        .enumerate()
        .skip(start + 1)
        .find(|(_, message)| id_of(message).is_some_and(|id| later.iter().any(|l| l == id)))
        .map_or(messages.len(), |(at, _)| at);

    messages
        .get(end - 1)
        .and_then(id_of)
        .map(str::to_owned)
        .ok_or_else(|| "OpenCode lists no messages for that turn".to_owned())
}

/* a cut with no boundary never copies everything */
pub async fn fork_from(
    source: &SessionApi,
    cut: Option<&SessionCut>,
) -> Result<SessionInfo, String> {
    let cut = cut.ok_or("this fork has no cut")?;

    match (cut.drops_run, cut.keep_until.as_deref()) {
        (Some(_), Some(before)) => {
            require_sent(&source.history_back_to(before).await?, before)?;
            source.fork(Some(before)).await
        }
        (Some(_), None) => source.fork(None).await,
        (None, Some(pin)) => fork_after(source, pin).await,
        (None, None) => {
            Err("this fork has no boundary, so it would copy later messages".to_owned())
        }
    }
}

/* nothing after pin: a post-fork read proves none */
async fn fork_after(source: &SessionApi, pin: &str) -> Result<SessionInfo, String> {
    let before = successor(&source.history_back_to(pin).await?, pin)?;

    if before.is_some() {
        return source.fork(before.as_deref()).await;
    }

    let forked = source.fork(None).await?;

    if successor(&source.history_back_to(pin).await?, pin)?.is_some() {
        return Err("The source chat changed while this fork was made. Send again.".to_owned());
    }

    Ok(forked)
}

/* a run's prompt id, else the ref OpenCode chose */
pub fn later_ids(runs: &[RunId], refs: &[String]) -> Vec<String> {
    runs.iter()
        .map(|run| prompt_message_id(*run))
        .chain(refs.iter().cloned())
        .collect()
}

pub async fn open_session(
    server: Starting,
    cwd: &str,
    session: &str,
    limit: Duration,
) -> Result<SessionApi, CutError> {
    let live = server.live().await.map_err(CutError::Unreadable)?;
    let api = SessionApi {
        endpoint: live.endpoint.clone(),
        session: session.to_owned(),
        directory: cwd.to_owned(),
        limit,
    };
    let held = api.info().await.map_err(CutError::Unreadable)?;

    if held.is_none() {
        return Err(CutError::NotFound(
            "OpenCode no longer has this chat's session".to_owned(),
        ));
    }

    Ok(api)
}

/* the first message after the turn ends, if any */
pub fn boundary_after_turn(
    messages: &[Value],
    prompt: &str,
    later: &[String],
) -> Result<Option<String>, String> {
    successor(messages, &turn_tail(messages, prompt, later)?)
}

/* read-only; only once the turn has ended */
pub async fn session_tail(
    server: Starting,
    query: &TailQuery,
    limit: Duration,
) -> Result<String, CutError> {
    let api = open_session(server, &query.cwd, &query.native_session_id.0, limit).await?;
    let prompt = query
        .kept_ref
        .clone()
        .unwrap_or_else(|| prompt_message_id(query.run_id));
    let later = later_ids(&query.later_runs, &query.later_refs);
    let messages = api
        .history_back_to(&prompt)
        .await
        .map_err(CutError::Unreadable)?;

    turn_tail(&messages, &prompt, &later).map_err(CutError::NotFound)
}

#[cfg(test)]
#[path = "fork-boundary-tests.rs"]
mod tests;
