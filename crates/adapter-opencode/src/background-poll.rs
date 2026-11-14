use std::collections::{BTreeMap, HashSet};
use std::sync::Arc;

use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind, ChatTasks};
use markhor_contract::ids::ConversationId;
use serde_json::Value;

use crate::background_watch::{Watched, Watchlist};
use crate::session_api::success_json;

const ACTIVE_PATH: &str = "/api/session/active";

pub async fn poll(watching: Arc<Watchlist>) -> Vec<ChatTasks> {
    let mut folders: BTreeMap<String, Vec<(ConversationId, Watched)>> = BTreeMap::new();

    for (chat, watched) in watching.all() {
        folders
            .entry(watched.directory.clone())
            .or_default()
            .push((chat, watched));
    }

    let mut told = Vec::new();

    for (directory, chats) in folders {
        let Some((_, first)) = chats.first() else {
            continue;
        };

        match busy_sessions(first).await {
            Ok(busy) => told.extend(chats.into_iter().map(|(chat, watched)| {
                let tasks = running_children(&watched.children, &busy);

                if tasks.is_empty() {
                    watching.forget(chat);
                }

                (chat, tasks)
            })),
            Err(error) => {
                tracing::warn!(%error, directory, "could not list busy opencode sessions")
            }
        }
    }

    told
}

fn running_children(children: &[String], busy: &HashSet<String>) -> Vec<BackgroundTask> {
    children
        .iter()
        .filter(|child| busy.contains(*child))
        .map(|child| BackgroundTask {
            id: child.clone(),
            kind: BackgroundTaskKind::Agent,
            description: "Sub-agent".to_owned(),
        })
        .collect()
}

/* no activity list: nothing busy */
async fn busy_sessions(watched: &Watched) -> Result<HashSet<String>, String> {
    let reply = watched
        .endpoint
        .call(
            "GET",
            ACTIVE_PATH,
            Some(&watched.directory),
            None,
            watched.limit,
        )
        .await
        .map_err(|error| format!("activity check failed: {error}"))?;

    if reply.status == 404 {
        return Ok(HashSet::new());
    }

    busy_ids(&success_json(&reply, "activity check")?)
}

fn busy_ids(value: &Value) -> Result<HashSet<String>, String> {
    let sessions = value
        .get("data")
        .unwrap_or(value)
        .as_object()
        .ok_or("OpenCode activity is not a session map")?;

    Ok(sessions
        .iter()
        .filter(|(_, state)| state.get("type").and_then(Value::as_str) != Some("idle"))
        .map(|(id, _)| id.clone())
        .collect())
}

#[cfg(test)]
#[path = "background-poll-tests.rs"]
mod tests;
