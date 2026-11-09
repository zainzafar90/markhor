#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::ids::ConversationId;
use serde_json::json;

use support::binary::{markhor_cli, text};
use support::bookmark::{block_id, chat_with_turns};
use support::controls_flow::set_controls;
use support::recovery::database;
use support::rewind::fork;
use support::server::TestServer;

const CONTROLS: &str =
    "SELECT conversation_id, permission_mode, plan, effort FROM conversations ORDER BY 1";

fn controls_of(dir: &std::path::Path) -> Vec<(String, String, String, String)> {
    let conn = database(dir);
    let mut statement = conn.prepare(CONTROLS).unwrap();

    statement
        .query_map([], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

#[tokio::test]
async fn a_rebuild_keeps_the_permissions_and_controls_a_fork_inherited() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 2).await;
    let body = json!({ "permission_mode": "full_access", "plan": "on", "effort": "high" });

    assert_eq!(set_controls(&client, chat, body).await, 200);

    let new_chat = ConversationId::new_v7();
    let forked = fork(&client, chat, new_chat, &block_id(commands[0])).await;

    assert_eq!(forked.status, 201, "{}", forked.body);
    server.stop();

    let before = controls_of(dir.path());
    let inherited = before
        .iter()
        .find(|row| row.0 == new_chat.to_string())
        .unwrap();

    assert_eq!(inherited.1, "full_access");

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];
    let output = markhor_cli(&args).await;

    assert!(output.status.success(), "{}", text(&output.stderr));
    assert_eq!(controls_of(dir.path()), before);
}
