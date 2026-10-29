use std::time::Duration;

use tokio::time::{sleep, timeout};

use crate::ffi::ffi_records::ConnectionState;
use crate::stream::stream_record::{Journal, Step, handle_record};
use crate::stream::stream_source::{ChunkBody, Opened, StreamEvents, StreamSource};
use crate::stream::stream_sse_parser::SseParser;
use crate::wire::wire_backoff::backoff_delay_ms;

/* the server heartbeats well inside this */
pub const HEARTBEAT_TIMEOUT: Duration = Duration::from_secs(45);

/* failed attempts in a row before the dot reads offline */
const OFFLINE_AFTER: u32 = 3;

#[derive(Debug, PartialEq, Eq)]
pub enum StreamEnd {
    /* start over: refetch, then open a new stream */
    Resync,
    Unauthorized,
}

enum Ended {
    Stop,
    Dropped,
}

async fn read_body<B: ChunkBody>(
    mut body: B,
    journal: Journal,
    events: &impl StreamEvents,
    cursor: &mut Option<String>,
) -> Ended {
    let mut parser = SseParser::new();

    loop {
        let chunk = match timeout(HEARTBEAT_TIMEOUT, body.next_chunk()).await {
            Ok(Ok(Some(chunk))) => chunk,
            /* silence, a failure or a clean close: reconnect */
            Ok(Ok(None) | Err(_)) | Err(_) => return Ended::Dropped,
        };

        for record in parser.feed_bytes(&chunk) {
            if handle_record(record, journal, events, cursor) == Step::Stop {
                return Ended::Stop;
            }
        }
    }
}

/* one SSE per server: resumes from the last id, backs off, never gives up */
pub async fn run_stream<S: StreamSource>(
    source: &mut S,
    events: &impl StreamEvents,
    journal: Journal,
    after: u64,
) -> StreamEnd {
    let mut cursor: Option<String> = None;
    let mut attempt: u32 = 0;

    loop {
        let wanted = cursor.clone().unwrap_or_else(|| after.to_string());

        match source.open(&wanted, cursor.as_deref()).await {
            Ok(Opened::Unauthorized) => {
                events.on_unauthorized();

                return StreamEnd::Unauthorized;
            }
            Ok(Opened::Body(body)) => {
                events.on_connection(ConnectionState::Connected);

                match read_body(body, journal, events, &mut cursor).await {
                    Ended::Stop => return StreamEnd::Resync,
                    /* a stream that connected resets backoff */
                    Ended::Dropped => attempt = 0,
                }
            }
            Ok(Opened::Refused(status)) => tracing::debug!(status, "stream refused"),
            Err(reason) => tracing::debug!(reason, "stream did not open"),
        }

        let state = if attempt >= OFFLINE_AFTER {
            ConnectionState::Offline
        } else {
            ConnectionState::Reconnecting
        };

        events.on_connection(state);
        sleep(Duration::from_millis(backoff_delay_ms(attempt))).await;
        attempt += 1;
    }
}
