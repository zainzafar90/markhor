use std::time::Duration;

use serde_json::Value;
use zenro_contract::adapter::{CutError, SessionCut, TailQuery};

use crate::api::SessionApi;
use crate::history_read::MESSAGE_WINDOW;
use crate::server::Starting;

fn id_of(message: &Value) -> Option<&str> {
    message.get("id").and_then(Value::as_str)
}

/* oldest first; the newest message is where a fork of the latest turn ends */
pub fn newest_id(messages: &[Value]) -> Result<String, String> {
    messages
        .last()
        .and_then(id_of)
        .map(str::to_owned)
        .ok_or_else(|| "OpenCode lists no messages in this session".to_owned())
}

/* fork's cut is exclusive: the first message after the pinned tail */
pub fn successor(messages: &[Value], tail: &str, window: usize) -> Result<Option<String>, String> {
    let ids: Vec<&str> = messages.iter().filter_map(id_of).collect();
    let starts_past = ids.first().is_some_and(|first| *first > tail);

    if messages.len() >= window && starts_past {
        return Err(
            "the source chat moved too far past this fork point for OpenCode to cut there"
                .to_owned(),
        );
    }

    Ok(ids.into_iter().find(|id| *id > tail).map(str::to_owned))
}

/* a cut with no boundary never copies the whole session */
pub async fn fork_before(
    source: &SessionApi,
    cut: Option<&SessionCut>,
) -> Result<Option<String>, String> {
    let cut = cut.ok_or("this fork has no cut")?;

    match (cut.drops_run, cut.keep_until.as_deref()) {
        (Some(_), before) => Ok(before.map(str::to_owned)),
        (None, Some(tail)) => successor(&source.messages().await?, tail, MESSAGE_WINDOW),
        (None, None) => {
            Err("this fork has no boundary, so it would copy later messages".to_owned())
        }
    }
}

/* read-only: the session's newest message, once its turn has ended */
pub async fn session_tail(
    server: Starting,
    query: &TailQuery,
    limit: Duration,
) -> Result<String, CutError> {
    let live = server.live().await.map_err(CutError::Unreadable)?;
    let api = SessionApi {
        endpoint: live.endpoint.clone(),
        session: query.native_session_id.0.clone(),
        directory: query.cwd.clone(),
        limit,
    };
    let held = api.info().await.map_err(CutError::Unreadable)?;

    if held.is_none() {
        return Err(CutError::NotFound(
            "OpenCode no longer has this chat's session".to_owned(),
        ));
    }

    let messages = api.messages().await.map_err(CutError::Unreadable)?;

    newest_id(&messages).map_err(CutError::NotFound)
}

#[cfg(test)]
#[path = "fork-boundary-tests.rs"]
mod tests;
