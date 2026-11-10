#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::ffi::OsStr;

use serde_json::json;

use support::binary::markhor_cli;
use support::flow::create_conversation;
use support::handoff::{pick, say, start};
use support::recovery::database;

fn stored_options(dir: &std::path::Path) -> Option<String> {
    database(dir)
        .query_row("SELECT agent_options FROM conversations", [], |row| {
            row.get(0)
        })
        .unwrap()
}

#[tokio::test]
async fn a_switch_clears_stored_options_the_way_a_rebuild_does() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;

    let set = client
        .post(
            &format!("/v1/conversations/{chat}/agent-options"),
            &json!({ "fast_mode": true }),
        )
        .await;

    assert_eq!(set.status, 200, "{}", set.body);
    pick(&client, chat, "codex").await;

    let live = stored_options(dir.path());

    server.stop();

    let args: [&OsStr; 3] = [
        "rebuild".as_ref(),
        "--data-dir".as_ref(),
        dir.path().as_ref(),
    ];

    assert!(markhor_cli(&args).await.status.success());
    assert_eq!(live, None);
    assert_eq!(stored_options(dir.path()), live);
}
