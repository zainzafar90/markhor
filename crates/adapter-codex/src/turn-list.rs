/* ported from T3 Code (MIT): apps/server/src/provider/CodexThreadRevert.ts */
use serde_json::{Value, json};

use crate::wire::text_at;

/* ponytail: 20 pages caps a runaway cursor */
pub const MAX_PAGES: usize = 20;
pub const PAGE_SIZE: u32 = 100;

/* order and detail are named, never left to the default */
pub fn list_params(thread: &str, cursor: Option<&str>) -> Value {
    json!({
        "threadId": thread,
        "cursor": cursor,
        "limit": PAGE_SIZE,
        "sortDirection": "desc",
        "itemsView": "summary",
    })
}

/* newest first: turn id, and whether this run sent it */
#[derive(Debug, PartialEq, Eq)]
pub struct TurnPage {
    pub turns: Vec<(String, bool)>,
    pub next: Option<String>,
}

pub fn read_page(page: &Value, run: &str) -> Result<TurnPage, String> {
    let turns = page
        .get("data")
        .and_then(Value::as_array)
        .ok_or("codex thread/turns/list has no data")?;

    Ok(TurnPage {
        turns: turns
            .iter()
            .map(|turn| (text_at(turn, "/id").to_owned(), sent_with_id(turn, run)))
            .collect(),
        next: page
            .get("nextCursor")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

fn sent_with_id(turn: &Value, run: &str) -> bool {
    turn.get("items")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .any(|item| text_at(item, "/type") == "userMessage" && text_at(item, "/clientId") == run)
}

#[cfg(test)]
#[path = "turn-list-tests.rs"]
mod tests;
