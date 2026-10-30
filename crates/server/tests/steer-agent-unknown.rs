#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script, Step};
use markhor_contract::adapter::AdapterEvent;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::flow::{
    command_status, create_conversation, for_command, journal, send_new, wait_status,
};
use support::server::TestServer;
use support::steer::{started_run, steer};

#[tokio::test]
async fn a_steer_the_agent_may_hold_stays_unknown_and_never_runs_again() {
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

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let first = send_new(&client, chat, "original").await;

    adapter.barriers().wait_reached(Point::MidStream).await;

    let run = started_run(&client, chat).await;

    assert_eq!(steer(&client, chat, id, run, "uncertain").await.status, 201);
    adapter.barriers().release(Point::MidStream);
    wait_status(&client, chat, first, CommandStatus::Completed).await;

    let events = journal(&client).await;

    assert_eq!(
        command_status(&client, chat, id).await,
        CommandStatus::DispatchUnknown
    );
    assert_eq!(for_command(&events, "command.requeued", id), 0);
    assert_eq!(for_command(&events, "run.dispatch_unknown", id), 1);
    assert_eq!(adapter.starts().len(), 1);
}
