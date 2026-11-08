#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;

use support::flow::create_conversation;
use support::handoff::{pick, start, switch_to};
use support::rewind::shown;

#[tokio::test]
async fn a_sheet_opened_before_another_device_switched_is_refused_as_stale() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let last = shown(&client, chat).await;

    assert_eq!(pick(&client, chat, "codex").await.status, 200);

    let stale = switch_to(
        &client,
        chat,
        json!({
            "harness": "claude",
            "fresh": false,
            "last_ordinal": last,
            "expected_agent": { "harness": "claude", "model": "default" },
        }),
    )
    .await;

    assert_eq!(stale.status, 409);
    assert_eq!(stale.value()["error"], json!("switch_stale"));

    let current = switch_to(
        &client,
        chat,
        json!({
            "harness": "claude",
            "fresh": false,
            "last_ordinal": last,
            "expected_agent": { "harness": "codex", "model": "default" },
        }),
    )
    .await;

    assert_eq!(current.status, 200);
    assert_eq!(
        current.value()["switched"]["agent"]["harness"],
        json!("claude")
    );
    server.stop();
}
