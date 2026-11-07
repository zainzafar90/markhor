use std::collections::VecDeque;

use axum::http::HeaderMap;
use axum::response::sse::Event as SseEvent;
use markhor_contract::live_output::{LIVE_OUTPUT_EVENT, LIVE_TAIL_EVENT, LiveOutput};
use tokio::sync::broadcast;

use crate::http::worktree_wire::accepts;
use crate::store::handle::Store;

/* older clients break on frames outside the journal */
pub fn wants_live(headers: &HeaderMap) -> bool {
    accepts(headers, "markhor-live-output=1")
}

/* no id: reconnects never replay */
pub struct LiveFeed {
    frames: Option<broadcast::Receiver<LiveOutput>>,
    tails: VecDeque<LiveOutput>,
}

impl LiveFeed {
    /* subscribe first: no gap */
    pub fn open(store: &Store, wanted: bool) -> Self {
        if !wanted {
            return Self {
                frames: None,
                tails: VecDeque::new(),
            };
        }

        let frames = store.live_outputs().subscribe();

        Self {
            frames: Some(frames),
            tails: store.live_outputs().snapshot().into(),
        }
    }

    pub fn next_tail(&mut self) -> Option<Result<SseEvent, axum::Error>> {
        let tail = self.tails.pop_front()?;

        Some(SseEvent::default().event(LIVE_TAIL_EVENT).json_data(tail))
    }

    /* None: feed closed; lag skips ahead */
    pub async fn next_delta(&mut self) -> Option<Result<SseEvent, axum::Error>> {
        let Some(frames) = self.frames.as_mut() else {
            return std::future::pending().await;
        };

        loop {
            match frames.recv().await {
                Ok(frame) => {
                    return Some(
                        SseEvent::default()
                            .event(LIVE_OUTPUT_EVENT)
                            .json_data(frame),
                    );
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => return None,
            }
        }
    }
}

#[cfg(test)]
#[path = "event-stream-live-tests.rs"]
mod tests;
