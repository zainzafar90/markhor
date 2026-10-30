#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::CommandId;
use markhor_contract::reply::{AcceptedReply, EnvironmentInfo, ErrorCode, ErrorReply};

use support::flow::wait_status;
use support::flow::{WAIT, create_conversation, for_command, head, journal, send, send_new};
use support::hub::Hub;
use support::sse::SseStream;

#[tokio::test]
async fn hub_streams_live_events_unbuffered_and_resumes_by_last_event_id() {
    let root = tempfile::tempdir().unwrap();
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

    let hub = Hub::start(root.path(), adapter);
    let mac = hub.through("mac");
    let conversation = create_conversation(&mac).await;
    let start = head(&mac).await;
    let path = format!("/v1/events?after={start}");
    let mut stream = SseStream::open(&mac, &path, None).await;
    let first = send_new(&mac, conversation, "go").await;
    let mut seen = Vec::new();

    while !seen
        .iter()
        .any(|event: &markhor_contract::event::EventEnvelope| {
            matches!(event.event, Event::RunText { .. })
        })
    {
        let frame = stream
            .next(WAIT)
            .await
            .expect("live event while the run waits");

        seen.push(serde_json::from_str(&frame.data).unwrap());
    }

    barriers.release(Point::MidStream);
    wait_status(&mac, conversation, first, CommandStatus::Completed).await;
    drop(stream);

    let second = send_new(&mac, conversation, "again").await;

    wait_status(&mac, conversation, second, CommandStatus::Completed).await;

    let all = journal(&hub.mac.client()).await;
    let last_seen = seen.last().unwrap().seq;
    let mut resumed = SseStream::open(&mac, &path, Some(&last_seen.to_string())).await;
    let missed = resumed.events_until(all.last().unwrap().seq, WAIT).await;
    let expected: Vec<_> = all.into_iter().filter(|e| e.seq > last_seen).collect();

    assert_eq!(
        missed, expected,
        "exactly the missed events, same ids as the mac"
    );
    assert!(resumed.next(Duration::from_millis(200)).await.is_none());
}

#[tokio::test]
async fn retried_command_through_the_hub_replays_and_runs_once() {
    let root = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let hub = Hub::start(root.path(), adapter.clone());
    let mac = hub.through("mac");
    let conversation = create_conversation(&mac).await;
    let command = CommandId::new_v7();
    let first = send(&mac, conversation, command, "hello").await;
    let retry = send(&mac, conversation, command, "hello").await;

    assert_eq!((first.status, retry.status), (201, 200));
    assert!(retry.json::<AcceptedReply>().replayed);

    wait_status(&mac, conversation, command, CommandStatus::Completed).await;

    let events = journal(&hub.mac.client()).await;

    assert_eq!(for_command(&events, "command.accepted", command), 1);
    assert_eq!(adapter.starts().len(), 1, "one run despite two posts");
}

#[tokio::test]
async fn hub_answers_with_the_peers_own_environment() {
    let root = tempfile::tempdir().unwrap();
    let hub = Hub::start(root.path(), FakeAdapter::new(Barriers::new()));
    let through: EnvironmentInfo = hub.through("mac").get("/v1/environment").await.json();
    let direct: EnvironmentInfo = hub.mac.client().get("/v1/environment").await.json();
    let own: EnvironmentInfo = hub.hub.client().get("/v1/environment").await.json();

    assert_eq!(through.environment_id, direct.environment_id);
    assert_ne!(through.environment_id, own.environment_id);
}

#[tokio::test]
async fn folder_browse_disk_imports_and_unknown_peers_are_not_forwarded() {
    let root = tempfile::tempdir().unwrap();
    let hub = Hub::start(root.path(), FakeAdapter::new(Barriers::new()));
    let mac = hub.through("mac");

    for path in ["/v1/browse", "/v1/peers", "/v1/conversations/../browse"] {
        let reply = mac.get(path).await;

        assert_eq!(reply.status, 404, "{path}");
    }

    let clone = mac.post("/v1/projects/clone", &serde_json::json!({})).await;
    let missing = hub.through("studio").get("/v1/environment").await;

    assert_eq!(clone.status, 404);
    assert_eq!(missing.json::<ErrorReply>().error, ErrorCode::NotFound);
}
