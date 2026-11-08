use std::path::Path;

use crate::app_server_probe::{Rpc, spawn_probe};
use crate::turn_list::{MAX_PAGES, list_params, read_page};
use markhor_contract::adapter::{CutError, ProbeError, TailQuery};

/* stored turn id wins; else the client id */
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
        let reply = rpc
            .call("thread/turns/list", list_params(&thread, cursor.as_deref()))
            .await?;
        let page = read_page(&reply, &run)?;

        if let Some(id) = turn_sent_by_run(&page.turns) {
            return Ok(id.to_owned());
        }

        cursor = page.next;

        if cursor.is_none() {
            return Err("that turn is not in Codex's history".to_owned());
        }
    }

    Err(format!(
        "codex thread/turns/list ran past {MAX_PAGES} pages"
    ))
}

/* turns arrive newest first; later turns skipped */
fn turn_sent_by_run(turns: &[(String, bool)]) -> Option<&str> {
    turns
        .iter()
        .find(|(_, ours)| *ours)
        .map(|(id, _)| id.as_str())
}

#[cfg(test)]
#[path = "cut-tail-tests.rs"]
mod tests;
