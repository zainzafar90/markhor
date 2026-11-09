#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::Point;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::flow::{journal, of_type, wait_status};
use support::steer::{live_turn, steer};

#[tokio::test]
async fn a_refused_steer_is_queued_with_the_reason_and_runs_once() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let id = CommandId::new_v7();

    live.adapter
        .refuse_steers(Some("The agent has too many messages waiting (256)."));
    assert_eq!(
        steer(&client, live.chat, id, live.run, "use staging")
            .await
            .status,
        201
    );

    wait_status(&client, live.chat, id, CommandStatus::Queued).await;

    let events = journal(&client).await;
    let requeued = of_type(&events, "command.requeued");
    let data = serde_json::to_value(requeued[0]).unwrap()["data"].clone();

    assert_eq!(requeued.len(), 1);
    assert_eq!(
        data["reason"],
        "The agent has too many messages waiting (256)."
    );
    assert!(of_type(&events, "run.steer_delivered").is_empty());

    live.adapter.refuse_steers(None);
    live.adapter.barriers().release(Point::MidStream);
    wait_status(&client, live.chat, id, CommandStatus::Completed).await;

    let starts: Vec<String> = live
        .adapter
        .starts()
        .iter()
        .map(|start| start.text.clone())
        .collect();

    assert_eq!(starts, ["build it", "use staging"]);
    assert_eq!(
        of_type(&journal(&client).await, "command.requeued").len(),
        1
    );
}

#[tokio::test]
async fn a_refusal_reason_never_carries_a_credential() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let id = CommandId::new_v7();

    live.adapter
        .refuse_steers(Some("rpc failed with sk-live-abcdef0123456789 rejected"));
    steer(&client, live.chat, id, live.run, "use staging").await;
    wait_status(&client, live.chat, id, CommandStatus::Queued).await;

    let events = journal(&client).await;
    let requeued = of_type(&events, "command.requeued");
    let data = serde_json::to_value(requeued[0]).unwrap()["data"].clone();
    let reason = data["reason"].as_str().unwrap();

    assert!(!reason.contains("sk-live"), "{reason}");
}
