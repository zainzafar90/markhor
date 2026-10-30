#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::event::Event;
use markhor_contract::ids::CommandId;
use markhor_contract::reply::AcceptedReply;

use support::flow::{create_conversation, journal, send, wait_status};
use support::server::TestServer;
use support::sse::SseStream;

#[tokio::test]
async fn two_concurrent_sends_get_distinct_positions_and_one_order() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().delay_ms(50).text("a").completed());
    adapter.push_script(Script::new().session().text("b").completed());

    let server = TestServer::start(dir.path(), adapter.clone());
    let desktop = server.client();
    let phone = server.client();
    let conversation = create_conversation(&desktop).await;
    let mut desktop_stream = SseStream::open(&desktop, "/v1/events?after=0", None).await;
    let mut phone_stream = SseStream::open(&phone, "/v1/events?after=0", None).await;
    let (one, two) = (CommandId::new_v7(), CommandId::new_v7());
    let (first, second) = tokio::join!(
        send(&desktop, conversation, one, "from desktop"),
        send(&phone, conversation, two, "from phone"),
    );

    assert_eq!((first.status, second.status), (201, 201));

    let first: AcceptedReply = first.json();
    let second: AcceptedReply = second.json();
    let mut positions = [first.receipt.queue_position, second.receipt.queue_position];

    positions.sort();
    assert_eq!(positions, [1, 2]);
    assert_ne!(first.receipt.seq, second.receipt.seq);

    wait_status(&desktop, conversation, one, CommandStatus::Completed).await;
    wait_status(&desktop, conversation, two, CommandStatus::Completed).await;

    let events = journal(&desktop).await;
    let head = events.last().unwrap().seq;
    let seen_by_desktop = desktop_stream.events_until(head, support::flow::WAIT).await;
    let seen_by_phone = phone_stream.events_until(head, support::flow::WAIT).await;
    let accepted: Vec<(CommandId, u64)> = events
        .iter()
        .filter_map(|event| match &event.event {
            Event::CommandAccepted(accepted) => {
                Some((accepted.receipt.command_id, accepted.receipt.queue_position))
            }
            _ => None,
        })
        .collect();
    let started: Vec<_> = events
        .iter()
        .filter(|event| matches!(event.event, Event::RunStarted { .. }))
        .map(|event| event.command_id.unwrap())
        .collect();

    assert_eq!(seen_by_desktop, events, "both clients see one order");
    assert_eq!(seen_by_phone, events);
    assert!(
        events.windows(2).all(|pair| pair[1].seq == pair[0].seq + 1),
        "seq is gapless"
    );
    assert_eq!(accepted.len(), 2);
    assert!(
        accepted[0].1 < accepted[1].1,
        "journal order matches queue order"
    );
    assert_eq!(
        started,
        vec![accepted[0].0, accepted[1].0],
        "runs follow queue order"
    );
    assert_eq!(adapter.starts().len(), 2);
}

#[tokio::test]
async fn conversations_run_concurrently_but_one_run_each() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(Script::new().session().delay_ms(300).completed());
    adapter.push_script(Script::new().session().delay_ms(300).completed());

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let left = create_conversation(&client).await;
    let right = create_conversation(&client).await;
    let left_cmd = support::flow::send_new(&client, left, "left").await;
    let right_cmd = support::flow::send_new(&client, right, "right").await;
    let queued = support::flow::send_new(&client, left, "left again").await;

    wait_status(&client, left, left_cmd, CommandStatus::Running).await;
    wait_status(&client, right, right_cmd, CommandStatus::Running).await;
    assert_eq!(
        support::flow::command_status(&client, left, queued).await,
        CommandStatus::Queued,
        "second send waits for the first run"
    );

    wait_status(&client, left, queued, CommandStatus::Completed).await;
    assert_eq!(adapter.starts().len(), 3);
}
