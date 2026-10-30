use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::response::sse::{Event, KeepAlive, Sse};
use base64ct::{Base64, Encoding};
use futures::Stream;
use markhor_contract::terminal::{OutputChunk, OutputSnapshot, TerminalEnd};
use tokio::sync::watch;
use tokio::time::Instant;

use crate::terminal::ring::Read;
use crate::terminal::shared::{Shared, ViewerGuard};

const CHUNK: usize = 32 * 1024;
/* sends to one viewer are spaced so a flood coalesces */
const MIN_GAP: Duration = Duration::from_millis(8);
const HEARTBEAT: Duration = Duration::from_secs(15);
/* a viewer that fell behind restarts from this much, not the whole tail */
const LAG_TAIL: usize = 128 * 1024;

type Item = Result<Event, Infallible>;

struct Viewer {
    shared: Arc<Shared>,
    _guard: ViewerGuard,
    /* None: the next event is a snapshot */
    cursor: Option<u64>,
    head: watch::Receiver<u64>,
    ended: watch::Receiver<Option<TerminalEnd>>,
    shutdown: watch::Receiver<bool>,
    snapshot_bytes: usize,
    last_sent: Instant,
    settled: bool,
    done: bool,
}

/* output after `after`, or the kept tail when it is None or too old */
pub fn output_stream(
    shared: Arc<Shared>,
    after: Option<u64>,
    shutdown: watch::Receiver<bool>,
) -> Sse<impl Stream<Item = Item>> {
    let viewer = Viewer {
        head: shared.head.subscribe(),
        ended: shared.ended.subscribe(),
        _guard: shared.viewer(),
        shared,
        cursor: after,
        shutdown,
        snapshot_bytes: usize::MAX,
        last_sent: Instant::now() - MIN_GAP,
        settled: false,
        done: false,
    };

    Sse::new(futures::stream::unfold(viewer, next_event))
        .keep_alive(KeepAlive::new().interval(HEARTBEAT).text("heartbeat"))
}

/* a shell that already ended: its end and nothing else */
pub fn ended_stream(end: TerminalEnd) -> Sse<impl Stream<Item = Item>> {
    let event = end_event(end);

    Sse::new(futures::stream::iter(event.into_iter().map(Ok)))
}

async fn next_event(mut viewer: Viewer) -> Option<(Item, Viewer)> {
    if viewer.done {
        return None;
    }

    loop {
        pace(&viewer).await;
        viewer.head.borrow_and_update();
        viewer.ended.borrow_and_update();

        let Some(from) = viewer.cursor else {
            let event = snapshot_event(&mut viewer)?;

            return Some((Ok(event), viewer));
        };

        match viewer.shared.read(from, CHUNK) {
            Read::Bytes { offset, data } => {
                let next = offset + data.len() as u64;
                let event = chunk_event(offset, next, &data)?;

                viewer.cursor = Some(next);
                viewer.last_sent = Instant::now();
                viewer.settled = false;

                return Some((Ok(event), viewer));
            }
            Read::Dropped | Read::Ahead => {
                viewer.cursor = None;
                viewer.snapshot_bytes = LAG_TAIL;
            }
            Read::Idle => {
                let ended = *viewer.ended.borrow();

                if let Some(end) = ended
                    && viewer.settled
                {
                    viewer.done = true;

                    return Some((Ok(end_event(end)?), viewer));
                }

                /* the end is set after the last bytes: read once more */
                viewer.settled = ended.is_some();

                if ended.is_none() && !wait_for_change(&mut viewer).await {
                    return None;
                }
            }
        }
    }
}

async fn pace(viewer: &Viewer) {
    if let Some(wait) = MIN_GAP.checked_sub(viewer.last_sent.elapsed()) {
        tokio::time::sleep(wait).await;
    }
}

/* false: the server is stopping */
async fn wait_for_change(viewer: &mut Viewer) -> bool {
    tokio::select! {
        changed = viewer.head.changed() => changed.is_ok(),
        changed = viewer.ended.changed() => changed.is_ok(),
        () = async { let _ = viewer.shutdown.wait_for(|stop| *stop).await; } => false,
    }
}

fn snapshot_event(viewer: &mut Viewer) -> Option<Event> {
    let snapshot = viewer.shared.snapshot(viewer.snapshot_bytes);
    let body = OutputSnapshot {
        offset: snapshot.end,
        dropped: snapshot.dropped,
        data: Base64::encode_string(&snapshot.data),
    };

    viewer.cursor = Some(snapshot.end);
    viewer.last_sent = Instant::now();
    viewer.settled = false;

    json_event("snapshot", Some(snapshot.end), &body)
}

fn chunk_event(offset: u64, next: u64, data: &[u8]) -> Option<Event> {
    let body = OutputChunk {
        offset,
        data: Base64::encode_string(data),
    };

    json_event("output", Some(next), &body)
}

fn end_event(end: TerminalEnd) -> Option<Event> {
    json_event("ended", None, &end)
}

fn json_event<T: serde::Serialize>(name: &str, id: Option<u64>, body: &T) -> Option<Event> {
    let event = Event::default().event(name);
    let event = match id {
        Some(id) => event.id(id.to_string()),
        None => event,
    };

    match event.json_data(body) {
        Ok(event) => Some(event),
        Err(error) => {
            tracing::error!(%error, event = name, "cannot encode a terminal event; closing stream");

            None
        }
    }
}
