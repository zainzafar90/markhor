use std::path::Path;

use markhor_contract::adapter::{CutError, ProbeError, TailQuery};
use serde_json::{Value, json};

use crate::app_server_probe::{Rpc, spawn_probe};
use crate::wire::text_at;

/* ponytail: 20 pages caps a runaway cursor */
const MAX_PAGES: usize = 20;
const PAGE_SIZE: u32 = 100;

/* the stored turn id wins; old runs are found by their client id */
pub fn resolve_tail(binary: &Path, query: &TailQuery) -> Result<String, CutError> {
    if let Some(turn) = &query.kept_ref {
        return Ok(turn.clone());
    }

    let thread = query.native_session_id.0.clone();
    let run = query.run_id.to_string();
    let reply = spawn_probe(
        binary,
        Path::new(&query.cwd),
        query.config_dir.as_deref(),
        move |rpc| sent_turn(rpc, thread, run),
    );

    match reply.blocking_recv() {
        Ok(Ok(turn)) => Ok(turn),
        Ok(Err(ProbeError::Failed(reason))) => Err(CutError::NotFound(reason)),
        Ok(Err(other)) => Err(CutError::Unreadable(other.to_string())),
        Err(_) => Err(CutError::Unreadable("codex did not answer".to_owned())),
    }
}

async fn sent_turn(mut rpc: Rpc, thread: String, run: String) -> Result<String, String> {
    let mut cursor: Option<String> = None;

    for _ in 0..MAX_PAGES {
        let params = json!({ "threadId": thread, "limit": PAGE_SIZE, "cursor": cursor });
        let page = rpc.call("thread/turns/list", params).await?;
        let turns = page
            .get("data")
            .and_then(Value::as_array)
            .ok_or("codex thread/turns/list has no data")?;
        let listed: Vec<(String, bool)> = turns
            .iter()
            .map(|turn| (text_at(turn, "/id").to_owned(), sent_with_id(turn, &run)))
            .collect();

        if let Some(id) = turn_sent_by_run(&listed) {
            return Ok(id.to_owned());
        }

        cursor = page
            .get("nextCursor")
            .and_then(Value::as_str)
            .map(str::to_owned);

        if cursor.is_none() {
            return Err("that turn is not in Codex's history".to_owned());
        }
    }

    Err(format!(
        "codex thread/turns/list ran past {MAX_PAGES} pages"
    ))
}

fn sent_with_id(turn: &Value, run: &str) -> bool {
    turn.get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|item| text_at(item, "/type") == "userMessage" && text_at(item, "/clientId") == run)
}

/* turns arrive newest first; later turns of the thread are skipped */
fn turn_sent_by_run(turns: &[(String, bool)]) -> Option<&str> {
    turns
        .iter()
        .find(|(_, ours)| *ours)
        .map(|(id, _)| id.as_str())
}

#[cfg(test)]
#[path = "cut-tail-tests.rs"]
mod tests;
