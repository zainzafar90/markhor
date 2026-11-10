use std::collections::VecDeque;
use std::time::Duration;

use axum::http::HeaderMap;
use axum::response::sse::Event as SseEvent;
use markhor_contract::clone_progress::{CLONE_PROGRESS_EVENT, CloneProgress};
use markhor_contract::live_output::{LIVE_OUTPUT_EVENT, LIVE_TAIL_EVENT, LiveOutput};
use tokio::sync::broadcast;
use tokio::time::{Instant, timeout_at};

use crate::http::worktree_wire::accepts;
use crate::run::live_text::{capped_lines, fold_progress};
use crate::store::handle::Store;

/* one frame per tool per window */
pub const COALESCE: Duration = Duration::from_millis(50);

/* older clients break on frames outside the journal */
pub fn wants_live(headers: &HeaderMap) -> bool {
    accepts(headers, "markhor-live-output=1")
}

/* clone frames are unknown to older clients */
pub fn wants_clone_progress(headers: &HeaderMap) -> bool {
    accepts(headers, "markhor-clone-progress=1")
}

/* a frame joins its tool's held one */
fn merge(held: &mut Vec<LiveOutput>, frame: LiveOutput) {
    let at = held
        .iter()
        .position(|other| other.run_id == frame.run_id && other.tool_id == frame.tool_id);

    match at {
        Some(at) if frame.replace => held[at] = frame,
        Some(at) => {
            fold_progress(&mut held[at].text, &frame.text);
            held[at].text = capped_lines(&held[at].text).to_owned();
        }
        None => held.push(frame),
    }
}

fn as_event(frame: LiveOutput) -> Result<SseEvent, axum::Error> {
    let name = match frame.replace {
        true => LIVE_TAIL_EVENT,
        false => LIVE_OUTPUT_EVENT,
    };

    SseEvent::default().event(name).json_data(frame)
}

pub struct CloneFeed {
    clones: Option<broadcast::Receiver<CloneProgress>>,
}

impl CloneFeed {
    pub fn open(store: &Store, wanted: bool) -> Self {
        Self {
            clones: wanted.then(|| store.live_outputs().subscribe_clones()),
        }
    }

    /* cancel-safe; pends when unwanted or idle */
    pub async fn next(&mut self) -> Result<SseEvent, axum::Error> {
        loop {
            let Some(clones) = self.clones.as_mut() else {
                return std::future::pending().await;
            };

            match clones.recv().await {
                Ok(progress) => {
                    return SseEvent::default()
                        .event(CLONE_PROGRESS_EVENT)
                        .json_data(progress);
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => std::future::pending().await,
            }
        }
    }
}

/* no id: reconnects never replay */
pub struct LiveFeed {
    frames: Option<broadcast::Receiver<LiveOutput>>,
    tails: VecDeque<LiveOutput>,
    held: Vec<LiveOutput>,
    window_end: Option<Instant>,
    ready: VecDeque<LiveOutput>,
}

impl LiveFeed {
    /* one lock: no gap, no repeat */
    pub fn open(store: &Store, wanted: bool) -> Self {
        let (frames, tails) = match wanted {
            true => {
                let (frames, tails) = store.live_outputs().join();

                (Some(frames), tails.into())
            }
            false => (None, VecDeque::new()),
        };

        Self {
            frames,
            tails,
            held: Vec::new(),
            window_end: None,
            ready: VecDeque::new(),
        }
    }

    pub fn next_tail(&mut self) -> Option<Result<SseEvent, axum::Error>> {
        let tail = self.tails.pop_front()?;

        Some(SseEvent::default().event(LIVE_TAIL_EVENT).json_data(tail))
    }

    fn release(&mut self) {
        self.window_end = None;
        self.ready.extend(self.held.drain(..));
    }

    /* None: feed closed; cancel-safe */
    pub async fn next_delta(&mut self) -> Option<Result<SseEvent, axum::Error>> {
        loop {
            if let Some(frame) = self.ready.pop_front() {
                return Some(as_event(frame));
            }

            let Some(frames) = self.frames.as_mut() else {
                return std::future::pending().await;
            };

            let received = match self.window_end {
                Some(end) => match timeout_at(end, frames.recv()).await {
                    Ok(received) => received,
                    Err(_) => {
                        self.release();
                        continue;
                    }
                },
                None => frames.recv().await,
            };

            match received {
                Ok(frame) => {
                    self.window_end
                        .get_or_insert_with(|| Instant::now() + COALESCE);
                    merge(&mut self.held, frame);
                }
                Err(broadcast::error::RecvError::Lagged(_)) => continue,
                Err(broadcast::error::RecvError::Closed) => {
                    self.release();

                    if self.ready.is_empty() {
                        return None;
                    }
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "event-stream-live-tests.rs"]
mod tests;
