use std::path::Path;

use serde_json::{Value, json};
use zenro_contract::adapter::{CutError, CutPoint, CutQuery, ProbeError};

use crate::app_server_probe::{Rpc, spawn_probe_in};
use crate::wire::text_at;

/* ponytail: 20 pages caps a runaway cursor */
const MAX_PAGES: usize = 20;
const PAGE_SIZE: u32 = 100;

/* the stored turn id wins; old runs are found by their client id */
pub fn resolve_cut(binary: &Path, query: &CutQuery) -> Result<CutPoint, CutError> {
    if let Some(kept) = &query.kept_ref {
        return Ok(Some(kept.clone()));
    }

    let thread = query.native_session_id.0.clone();
    let run = query.drops_run.to_string();
    let reply = spawn_probe_in(
        binary,
        Path::new(&query.cwd),
        query.config_dir.as_deref(),
        move |rpc| kept_turn(rpc, thread, run),
    );

    match reply.blocking_recv() {
        Ok(Ok(kept)) => Ok(Some(kept)),
        Ok(Err(ProbeError::Failed(reason))) => Err(CutError::NotFound(reason)),
        Ok(Err(other)) => Err(CutError::Unreadable(other.to_string())),
        Err(_) => Err(CutError::Unreadable("codex did not answer".to_owned())),
    }
}

async fn kept_turn(mut rpc: Rpc, thread: String, run: String) -> Result<String, String> {
    let mut ids: Vec<(String, bool)> = Vec::new();
    let mut cursor: Option<String> = None;

    for _ in 0..MAX_PAGES {
        let params = json!({ "threadId": thread, "limit": PAGE_SIZE, "cursor": cursor });
        let page = rpc.call("thread/turns/list", params).await?;
        let turns = page
            .get("data")
            .and_then(Value::as_array)
            .ok_or("codex thread/turns/list has no data")?;

        ids.extend(
            turns
                .iter()
                .map(|turn| (text_at(turn, "/id").to_owned(), sent_with_id(turn, &run))),
        );
        cursor = page
            .get("nextCursor")
            .and_then(Value::as_str)
            .map(str::to_owned);

        match older_than_target(&ids) {
            Lookup::Found(kept) => return Ok(kept),
            Lookup::Missing if cursor.is_none() => {
                return Err("that turn is not in Codex's history".to_owned());
            }
            Lookup::Missing | Lookup::NeedsOlder => {}
        }

        if cursor.is_none() {
            return Err("nothing comes before that turn in Codex's history".to_owned());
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

#[derive(Debug, PartialEq, Eq)]
pub enum Lookup {
    Found(String),
    /* the target is the oldest turn listed so far */
    NeedsOlder,
    Missing,
}

/* turns arrive newest first, so the kept turn follows the target */
pub fn older_than_target(turns: &[(String, bool)]) -> Lookup {
    let Some(index) = turns.iter().position(|(_, ours)| *ours) else {
        return Lookup::Missing;
    };

    match turns.get(index + 1) {
        Some((kept, _)) => Lookup::Found(kept.clone()),
        None => Lookup::NeedsOlder,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn turns(marks: &[(&str, bool)]) -> Vec<(String, bool)> {
        marks
            .iter()
            .map(|(id, ours)| ((*id).to_owned(), *ours))
            .collect()
    }

    #[test]
    fn the_kept_turn_is_the_one_just_older_than_the_target() {
        let listed = turns(&[("t3", false), ("t2", true), ("t1", false)]);

        assert_eq!(older_than_target(&listed), Lookup::Found("t1".to_owned()));
    }

    #[test]
    fn a_target_at_the_end_of_a_page_needs_the_next_page() {
        let listed = turns(&[("t3", false), ("t2", true)]);

        assert_eq!(older_than_target(&listed), Lookup::NeedsOlder);
    }

    #[test]
    fn a_target_nobody_listed_is_missing() {
        assert_eq!(
            older_than_target(&turns(&[("t2", false), ("t1", false)])),
            Lookup::Missing
        );
    }
}
