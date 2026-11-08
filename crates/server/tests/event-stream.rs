#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::{Event, ResyncRequired};
use markhor_contract::resync::STREAM_RETRY_MS;

use support::fixture::fixture;
use support::flow::{WAIT, create_conversation, head, journal, send_new, wait_status};
use support::server::TestServer;
use support::sse::SseStream;

#[tokio::test]
async fn reconnect_with_last_event_id_gets_exactly_the_missed_events() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let first = send_new(&client, conversation, "first").await;

    wait_status(&client, conversation, first, CommandStatus::Completed).await;

    let seen_head = head(&client).await;
    let mut stream = SseStream::open(&client, "/v1/events?after=0", None).await;
    let seen = stream.events_until(seen_head, WAIT).await;

    drop(stream);

    let second = send_new(&client, conversation, "second").await;

    wait_status(&client, conversation, second, CommandStatus::Completed).await;

    let all = journal(&client).await;
    let last_id = seen.last().unwrap().seq.to_string();
    let mut resumed = SseStream::open(&client, "/v1/events?after=0", Some(&last_id)).await;
    let missed = resumed.events_until(all.last().unwrap().seq, WAIT).await;

    assert_eq!(seen, all[..seen.len()]);
    assert_eq!(
        missed,
        all[seen.len()..],
        "exactly the missed events, Last-Event-ID wins"
    );
    assert!(
        resumed.next(Duration::from_millis(200)).await.is_none(),
        "nothing extra"
    );
}

#[tokio::test]
async fn live_events_arrive_in_order_and_are_durable_once_seen() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let adapter = FakeAdapter::new(barriers.clone());

    adapter.push_script(
        Script::new()
            .session()
            .text("streamed")
            .barrier(Point::MidStream)
            .completed(),
    );
    barriers.arm(Point::MidStream);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let start = head(&client).await;
    let mut stream = SseStream::open(&client, &format!("/v1/events?after={start}"), None).await;
    let command = send_new(&client, conversation, "go").await;
    let mut seen = Vec::new();

    while !seen
        .iter()
        .any(|event: &markhor_contract::event::EventEnvelope| {
            matches!(event.event, Event::RunText { .. })
        })
    {
        let frame = stream.next(WAIT).await.expect("live event");

        seen.push(serde_json::from_str(&frame.data).unwrap());
    }

    server.crash();

    let server = TestServer::start(dir.path(), adapter);
    let after = journal(&server.client()).await;

    for event in &seen {
        assert!(
            after.contains(event),
            "seen event {} was committed before broadcast",
            event.seq
        );
    }

    assert!(seen.windows(2).all(|pair| pair[1].seq == pair[0].seq + 1));
    assert_eq!(seen[0].command_id, Some(command));
}

#[tokio::test]
async fn bad_or_ahead_cursors_are_rejected_or_resynced() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();

    create_conversation(&client).await;

    assert_eq!(
        client.get("/v1/events").await.status,
        400,
        "a cursor is required"
    );
    assert_eq!(client.get("/v1/events?after=x").await.status, 400);

    let bad_header = SseStream::open(&client, "/v1/events?after=0", Some("nope")).await;

    assert_eq!(bad_header.status, 400);

    let mut ahead = SseStream::open(&client, "/v1/events?after=999", None).await;
    let frame = ahead.next(WAIT).await.expect("resync");

    assert_eq!(frame.event.as_deref(), Some("resync_required"));
    assert!(frame.data.contains("cursor is ahead of the journal"));

    let mut current = SseStream::open(&client, "/v1/events?after=0&generation=1", None).await;
    let first = current.next(WAIT).await.expect("event");

    assert_eq!(first.id.as_deref(), Some("1"));
}

#[tokio::test]
async fn stale_generation_gets_resync_required_like_the_fixture() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let mut stream = SseStream::open(&client, "/v1/events?after=0&generation=2", None).await;
    let frame = stream.next(WAIT).await.expect("resync frame");
    let body: ResyncRequired = serde_json::from_str(&frame.data).unwrap();
    let expected: ResyncRequired =
        serde_json::from_value(fixture("stream-resync-required")).unwrap();

    assert_eq!(stream.status, 200);
    assert_eq!(frame.event.as_deref(), Some("resync_required"));
    assert_eq!(body.reason, expected.reason);
    assert_eq!(body.journal_generation, 1);
    assert!(
        stream.next(WAIT).await.is_none(),
        "stream ends after resync"
    );
}

#[tokio::test]
async fn the_stream_tells_the_client_when_it_will_retry() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let seen_head = head(&client).await;
    let mut stream = SseStream::open(&client, &format!("/v1/events?after={seen_head}"), None).await;

    assert!(stream.next(Duration::from_millis(300)).await.is_none());
    assert_eq!(stream.retry_ms(), Some(STREAM_RETRY_MS));
}
