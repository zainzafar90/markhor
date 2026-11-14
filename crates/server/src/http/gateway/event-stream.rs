use std::collections::VecDeque;
use std::convert::Infallible;
use std::sync::Arc;
use std::time::Duration;

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::http::HeaderMap;
use axum::response::sse::{Event as SseEvent, KeepAlive, Sse};
use futures::{Stream, StreamExt};
use markhor_contract::event::ResyncRequired;
use markhor_contract::ids::Seq;
use markhor_contract::resync::STREAM_RETRY_MS;
use serde::Deserialize;
use tokio::sync::watch;

use crate::http::error::ApiError;
use crate::http::event_stream_background::{BackgroundFeed, wants_background_tasks};
use crate::http::event_stream_cursor::{cursor_from, resync_reason};
use crate::http::event_stream_live::{CloneFeed, LiveFeed, wants_clone_progress, wants_live};
use crate::http::query_number::empty_as_none;
use crate::http::worktree_wire::{modern, visible_event};
use crate::journal::read::{StoredEvent, events_after};
use crate::server_app::App;
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

const BATCH: u32 = 256;
const HEARTBEAT: Duration = Duration::from_secs(15);

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EventsQuery {
    #[serde(default, deserialize_with = "empty_as_none")]
    pub after: Option<u64>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub generation: Option<u64>,
}

struct Cursor {
    store: Store,
    meta: EnvironmentMeta,
    head: watch::Receiver<Seq>,
    shutdown: watch::Receiver<bool>,
    last: Seq,
    pending: VecDeque<StoredEvent>,
    resync: Option<&'static str>,
    done: bool,
    modern: bool,
    live: LiveFeed,
    clones: CloneFeed,
    background: BackgroundFeed,
}

pub async fn get_events(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    query: Result<Query<EventsQuery>, QueryRejection>,
) -> Result<Sse<impl Stream<Item = Result<SseEvent, Infallible>>>, ApiError> {
    let meta = app.store.meta();
    let Query(query) =
        query.map_err(|error| ApiError::invalid(meta.environment_id, error.body_text()))?;
    let after = cursor_from(&headers, query.after)
        .map_err(|message| ApiError::invalid(meta.environment_id, message))?;
    let head = app.store.subscribe_head();
    let resync = resync_reason(meta, query.generation, after, *head.borrow());

    tracing::info!(after, ?resync, "event stream opened");

    let cursor = Cursor {
        store: app.store.clone(),
        meta,
        head,
        shutdown: app.shutdown.clone(),
        last: after,
        pending: VecDeque::new(),
        resync,
        done: false,
        modern: modern(&headers),
        live: LiveFeed::open(&app.store, wants_live(&headers)),
        clones: CloneFeed::open(&app.store, wants_clone_progress(&headers)),
        background: BackgroundFeed::open(&app.store, wants_background_tasks(&headers)),
    };
    let retry = SseEvent::default().retry(Duration::from_millis(STREAM_RETRY_MS));
    let stream = futures::stream::once(std::future::ready(Ok(retry)))
        .chain(futures::stream::unfold(cursor, next_event));

    Ok(Sse::new(stream).keep_alive(KeepAlive::new().interval(HEARTBEAT).text("heartbeat")))
}

async fn next_event(mut cursor: Cursor) -> Option<(Result<SseEvent, Infallible>, Cursor)> {
    if cursor.done {
        return None;
    }

    if let Some(reason) = cursor.resync.take() {
        cursor.done = true;

        let body = ResyncRequired {
            environment_id: cursor.meta.environment_id,
            journal_generation: cursor.meta.journal_generation,
            reason: reason.to_owned(),
        };

        return match SseEvent::default().event("resync_required").json_data(body) {
            Ok(event) => Some((Ok(event), cursor)),
            Err(error) => {
                tracing::error!(%error, "cannot encode resync_required; closing stream");
                None
            }
        };
    }

    loop {
        if let Some(tail) = cursor.live.next_tail() {
            match tail {
                Ok(sse) => return Some((Ok(sse), cursor)),
                Err(error) => tracing::warn!(%error, "cannot encode live output tail"),
            }

            continue;
        }

        if let Some(event) = cursor.pending.pop_front() {
            cursor.last = event.seq;

            match visible_event(cursor.modern, &event.envelope) {
                Ok(false) => continue,
                Ok(true) => {}
                Err(error) => {
                    tracing::error!(%error, "cannot encode journal event");

                    return None;
                }
            }

            let sse = SseEvent::default()
                .id(event.seq.to_string())
                .data(event.envelope);

            return Some((Ok(sse), cursor));
        }

        if *cursor.shutdown.borrow() {
            return None;
        }

        cursor.head.borrow_and_update();

        let last = cursor.last;
        let read = cursor
            .store
            .read(move |conn| events_after(conn, last, BATCH))
            .await;

        match read {
            Ok(events) if !events.is_empty() => {
                cursor.pending.extend(events);
                continue;
            }
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(%error, last, "event stream read failed; closing for reconnect");

                return None;
            }
        }

        tokio::select! {
            changed = cursor.head.changed() => if changed.is_err() { return None },
            _ = cursor.shutdown.changed() => return None,
            clone = cursor.clones.next() => match clone {
                Ok(sse) => return Some((Ok(sse), cursor)),
                Err(error) => tracing::warn!(%error, "cannot encode clone progress"),
            },
            update = cursor.background.next() => match update {
                Ok(sse) => return Some((Ok(sse), cursor)),
                Err(error) => tracing::warn!(%error, "cannot encode background tasks"),
            },
            frame = cursor.live.next_delta() => match frame {
                Some(Ok(sse)) => return Some((Ok(sse), cursor)),
                Some(Err(error)) => tracing::warn!(%error, "cannot encode live output"),
                None => return None,
            },
        }
    }
}
