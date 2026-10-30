#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script, Step};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::command::CommandStatus;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};

use support::control::{resolve, resume};
use support::flow::{command_status, journal, of_type, send_new, wait_status};
use support::server::TestServer;
use support::steer::{started_run, steer};

async fn opencode_chat(client: &support::client::Client) -> ConversationId {
    let id = ConversationId::new_v7();
    let reply = client
        .post(
            "/v1/conversations",
            &serde_json::json!({ "conversation_id": id, "harness": "opencode" }),
        )
        .await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    id
}

#[tokio::test]
async fn an_unknown_steer_fences_the_session_until_the_user_resolves_it() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let id = CommandId::new_v7();
    let unknown = AdapterEvent::SteerUnknown {
        command_id: id,
        reason: "take-back not confirmed".to_owned(),
    };

    adapter.push_script(
        Script::new()
            .session()
            .barrier(Point::MidStream)
            .step(Step::Emit(unknown))
            .completed(),
    );
    adapter.barriers().arm(Point::MidStream);
    adapter.hold_steers(true);

    let server =
        TestServer::start_harnesses(dir.path(), vec![(Harness::Opencode, adapter.clone())]);
    let client = server.client();
    let chat = opencode_chat(&client).await;
    let first = send_new(&client, chat, "original").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let run = started_run(&client, chat).await;

    assert_eq!(steer(&client, chat, id, run, "uncertain").await.status, 201);

    let behind = send_new(&client, chat, "behind").await;

    adapter.barriers().release(Point::MidStream);
    wait_status(&client, chat, first, CommandStatus::Completed).await;
    tokio::time::sleep(Duration::from_millis(400)).await;

    assert_eq!(
        command_status(&client, chat, behind).await,
        CommandStatus::Queued
    );
    assert_eq!(adapter.starts().len(), 1);

    /* an explicit resume cannot wake the stranded steer either */
    assert_eq!(resume(&client, chat).await, 200);
    tokio::time::sleep(Duration::from_millis(400)).await;
    assert_eq!(adapter.starts().len(), 1);

    assert_eq!(resolve(&client, id, "cancel").await.0, 200);
    wait_status(&client, chat, behind, CommandStatus::Completed).await;

    /* the stranded steer may sit in the first session: the next turn gets a new one */
    let starts = adapter.starts();

    assert_eq!(starts.len(), 2);
    assert!(!starts[1].resume);
    assert_ne!(starts[1].native_session_id, starts[0].native_session_id);

    /* the new session is told what happened before, and the user sees the restart */
    assert!(
        starts[1].text.contains("Earlier conversation in this chat"),
        "{}",
        starts[1].text
    );
    assert!(starts[1].text.contains("original"), "{}", starts[1].text);
    assert!(starts[1].text.ends_with("behind"), "{}", starts[1].text);

    let events = journal(&client).await;
    let divider = of_type(&events, "run.handoff");

    assert_eq!(divider.len(), 1);
    assert!(matches!(
        &divider[0].event,
        markhor_contract::event::Event::RunHandoff(handoff)
            if handoff.facts.switch_kind == markhor_contract::handoff::SwitchKind::Fresh
    ));
}
