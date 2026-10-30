#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::bookmark::BookmarkList;
use markhor_contract::command::CommandStatus;
use serde_json::json;

use support::binary::{markhor_cli, text};
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

#[tokio::test]
async fn a_rebuild_derives_bookmarks_from_the_journal_not_from_the_table() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let chat = create_conversation(&client).await;
    let kept = send_new(&client, chat, "keep this one").await;
    let dropped = send_new(&client, chat, "unmark this one").await;

    for command in [kept, dropped] {
        wait_status(&client, chat, command, CommandStatus::Completed).await;
    }

    for (command, on) in [(kept, true), (dropped, true), (dropped, false)] {
        let body = json!({ "block_id": format!("cmd:{command}"), "bookmarked": on });
        let path = format!("/v1/conversations/{chat}/bookmarks");

        assert_eq!(client.post(&path, &body).await.status, 200);
    }

    server.stop();
    database(dir.path())
        .execute_batch("DELETE FROM message_bookmarks;")
        .unwrap();

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let list: BookmarkList = server
        .client()
        .get(&format!("/v1/conversations/{chat}/bookmarks"))
        .await
        .json();
    let prompts: Vec<&str> = list
        .bookmarks
        .iter()
        .map(|each| each.prompt.as_str())
        .collect();

    assert_eq!(prompts, ["keep this one"]);
    server.stop();
}
