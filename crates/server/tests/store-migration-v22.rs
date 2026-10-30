#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use markhor_server::SCHEMA_VERSION;

use support::attachment::{PNG, upload};
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_attachments::undo_v22;
use support::server::TestServer;

#[tokio::test]
async fn a_v21_server_gains_attachments_and_steer_statuses_and_keeps_its_chats() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "before the upgrade").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;
    server.stop();
    undo_v22(&database(dir.path()));

    let narrowed = database(dir.path())
        .execute(
            "UPDATE command_states SET status = 'steering' WHERE command_id = ?1",
            [command.to_string()],
        )
        .is_err();

    assert!(narrowed, "v21 refuses the steer statuses");

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let version: i64 = database(dir.path())
        .query_row("SELECT schema_version FROM environment", [], |row| {
            row.get(0)
        })
        .unwrap();

    upload(&client, chat, "after.png", "image", "image/png", PNG).await;
    wait_status(&client, chat, command, CommandStatus::Completed).await;
    assert_eq!(version, SCHEMA_VERSION);
    assert!(
        database(dir.path())
            .execute(
                "UPDATE command_states SET status = 'delivered' WHERE command_id = ?1",
                [command.to_string()],
            )
            .is_ok(),
        "v22 accepts the steer statuses"
    );
}
