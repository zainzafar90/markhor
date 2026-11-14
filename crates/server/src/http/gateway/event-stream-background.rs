use axum::http::HeaderMap;
use axum::response::sse::Event as SseEvent;
use markhor_contract::background_task::{BACKGROUND_TASKS_EVENT, BackgroundTasksUpdate};
use tokio::sync::broadcast;

use crate::http::worktree_wire::accepts;
use crate::store::handle::Store;

/* older clients break on frames outside the journal */
pub fn wants_background_tasks(headers: &HeaderMap) -> bool {
    accepts(headers, "markhor-background-tasks=1")
}

pub struct BackgroundFeed {
    updates: Option<broadcast::Receiver<BackgroundTasksUpdate>>,
}

impl BackgroundFeed {
    pub fn open(store: &Store, wanted: bool) -> Self {
        Self {
            updates: wanted.then(|| store.background_tasks().subscribe()),
        }
    }

    /* cancel-safe; pends when unwanted or idle */
    pub async fn next(&mut self) -> Result<SseEvent, axum::Error> {
        loop {
            let Some(updates) = self.updates.as_mut() else {
                return std::future::pending().await;
            };

            match updates.recv().await {
                Ok(update) => {
                    return SseEvent::default()
                        .event(BACKGROUND_TASKS_EVENT)
                        .json_data(update);
                }
                Err(broadcast::error::RecvError::Lagged(missed)) => {
                    tracing::warn!(missed, "background task updates lagged");
                }
                Err(broadcast::error::RecvError::Closed) => std::future::pending().await,
            }
        }
    }
}

#[cfg(test)]
#[path = "event-stream-background-tests.rs"]
mod tests;
