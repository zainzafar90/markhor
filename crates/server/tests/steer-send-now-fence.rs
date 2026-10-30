#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Point, Script};
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::control::resume;
use support::flow::{send_new, wait_status};
use support::steer::live_turn;

#[tokio::test]
async fn a_requeued_steer_that_runs_alone_and_goes_unknown_is_an_ordinary_unknown_run() {
    let dir = tempfile::tempdir().unwrap();
    let live = live_turn(dir.path()).await;
    let client = live.server.client();
    let row = send_new(&client, live.chat, "promoted then missed").await;

    wait_status(&client, live.chat, row, CommandStatus::Queued).await;
    live.adapter.hold_steers(true);
    live.adapter
        .push_script(Script::new().session().end(TurnEndStatus::Unknown, None));

    let body = json!({ "expected_run_id": live.run, "text": "promoted then missed" });
    let reply = client
        .post(&format!("/v1/commands/{row}/steer"), &body)
        .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    live.adapter.barriers().release(Point::MidStream);
    wait_status(&client, live.chat, row, CommandStatus::DispatchUnknown).await;
    live.adapter.hold_steers(false);

    let behind = send_new(&client, live.chat, "later").await;

    assert_eq!(resume(&client, live.chat).await, 200);
    wait_status(&client, live.chat, behind, CommandStatus::Completed).await;
}
