#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::block::{ConversationList, ConversationSummary};
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::binary::markhor_cli;
use support::client::Client;
use support::flow::{create_conversation, head, send_new, wait_status};
use support::recovery::database;
use support::schema_undo_steps::undo_to;
use support::server::TestServer;

const TAMPER_MARKS: &str = "
UPDATE conversations SET seen_seq = 0, pinned = 0, snooze_after_seq = NULL, snooze_until = NULL;
";

async fn listed(client: &Client) -> Vec<ConversationSummary> {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
}

#[tokio::test]
async fn v12_chats_start_out_seen_so_an_upgrade_lights_no_dots() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "before the upgrade").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let at_upgrade = head(&client).await;

    server.stop();
    undo_to(&database(dir.path()), 12);

    let server = TestServer::start(dir.path(), adapter);
    let chats = listed(&server.client()).await;

    assert_eq!(chats[0].marks.seen_seq, at_upgrade);
    assert!(chats[0].output_seq <= chats[0].marks.seen_seq);
}

#[tokio::test]
async fn rebuild_restores_journaled_marks() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let path = format!("/v1/conversations/{chat}/marks");

    for body in [
        json!({ "mark": "pin", "pinned": true }),
        json!({ "mark": "snooze", "until": null }),
        json!({ "mark": "seen", "seq": head(&client).await }),
    ] {
        assert_eq!(client.post(&path, &body).await.status, 200, "{body}");
    }

    let before = listed(&client).await;

    server.stop();
    database(dir.path()).execute_batch(TAMPER_MARKS).unwrap();

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];

    assert!(markhor_cli(&args).await.status.success());

    let server = TestServer::start(dir.path(), adapter);

    assert_eq!(listed(&server.client()).await, before);
    assert!(before[0].marks.pinned && before[0].marks.snooze.is_some());
}
