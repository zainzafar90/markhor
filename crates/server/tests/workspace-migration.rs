#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;

use support::binary::{markhor_cli, text};
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;
use support::snapshot::snapshot;
use support::workspace::home;
use support::workspace_flow::workspace_flow;

/* v7 history, then workspaces, then a rebuild */
#[tokio::test]
async fn a_migrated_database_takes_workspaces_and_rebuilds_them() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let old = create_conversation(&client).await;
    let command = send_new(&client, old, "before workspaces").await;

    wait_status(&client, old, command, CommandStatus::Completed).await;
    server.stop();
    undo_to(&database(dir.path()), 7);

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    workspace_flow(&client, &home(&server)).await;

    let before = snapshot(&client, dir.path(), &["before"]).await;

    server.stop();

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));

    let server = TestServer::start(dir.path(), adapter);
    let after = snapshot(&server.client(), dir.path(), &["before"]).await;

    assert_eq!(after, before);
    assert_eq!(before["projects"]["projects"].as_array().unwrap().len(), 1);
    assert_eq!(
        before["list"]["conversations"][0]["conversation_id"],
        serde_json::json!(old)
    );
    assert_eq!(
        before["list"]["conversations"][0]["project_id"],
        serde_json::Value::Null
    );
    assert_eq!(
        before["archived"]["conversations"][0]["archived"],
        serde_json::json!(true)
    );
}
