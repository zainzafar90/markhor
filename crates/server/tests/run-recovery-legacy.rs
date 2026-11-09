#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::command::CommandStatus;

use support::control::reached;
use support::flow::{command_status, create_conversation, send_new};
use support::recovery::database;
use support::server::TestServer;

#[tokio::test]
async fn a_legacy_active_run_without_a_dispatch_row_boots_and_stays_unknown() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let conversation = create_conversation(&client).await;

    barriers.arm(Point::AfterClaim);

    let claimed = send_new(&client, conversation, "legacy").await;

    reached(&barriers, Point::AfterClaim).await;
    server.crash();

    /* schema v1-v3 runs never got a dispatch row */
    database(dir.path())
        .execute_batch("DROP TRIGGER run_dispatches_no_delete; DELETE FROM run_dispatches;")
        .unwrap();

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert_eq!(
        command_status(&server.client(), conversation, claimed).await,
        CommandStatus::DispatchUnknown
    );
    server.stop();
}
