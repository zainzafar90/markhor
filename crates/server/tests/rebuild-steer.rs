#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter};

use support::binary::{markhor_cli, text};
use support::recovery::database;
use support::server::TestServer;
use support::snapshot::snapshot;
use support::steer::steer_flow;

/* promoted rows and parked replies are derived too */
const TAMPER: &str = "
DELETE FROM block_search;
DELETE FROM blocks;
UPDATE command_states SET status = 'queued', run_id = NULL, steer_run_id = NULL;
";

#[tokio::test]
async fn rebuild_recreates_send_now_steers_and_parked_replies() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());

    steer_flow(&server.client(), &adapter).await;

    let before = snapshot(&server.client(), dir.path(), &["background"]).await;

    server.stop();
    database(dir.path()).execute_batch(TAMPER).unwrap();

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));

    let server = TestServer::start(dir.path(), adapter);
    let after = snapshot(&server.client(), dir.path(), &["background"]).await;

    assert_eq!(before["searches"][0]["hits"].as_array().unwrap().len(), 1);
    assert_eq!(after, before);
}
