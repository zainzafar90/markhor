#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::adapter::AdapterNote;
use markhor_contract::background_task::BackgroundTasksReply;
use markhor_contract::block::ConversationStatus;
use serde_json::json;
use support::background::{chat_that_ran, start, tasks_note, tell, until};

const SWITCHES: &str = "/v1/settings/background-tasks";

#[tokio::test]
async fn the_switch_defaults_on_and_a_turned_off_agent_keeps_no_list() {
    let dir = tempfile::tempdir().unwrap();
    let (server, adapter) = start(dir.path());
    let client = server.client();
    let chat = chat_that_ran(&client).await;
    let reply: BackgroundTasksReply = client.get(SWITCHES).await.json();

    assert!((reply.claude, reply.codex, reply.opencode) == (true, true, true));

    tasks_note(&adapter, chat, 2).await;
    until(&client, chat, |item| item.background_task_count == 2).await;

    let off = client
        .post(
            SWITCHES,
            &json!({ "claude": false, "codex": true, "opencode": true }),
        )
        .await;
    let reply: BackgroundTasksReply = off.json();

    assert!(!reply.claude);
    until(&client, chat, |item| item.background_task_count == 0).await;
    tasks_note(&adapter, chat, 2).await;
    tell(
        &adapter,
        AdapterNote::Awake {
            conversation_id: chat,
            awake: true,
        },
    )
    .await;

    let working = until(&client, chat, |item| {
        item.status == ConversationStatus::Running
    })
    .await;

    assert!(working.background_tasks.is_empty());
}

#[tokio::test]
async fn a_bad_switch_body_is_rejected_and_a_good_one_survives_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _adapter) = start(dir.path());
    let client = server.client();
    let missing = client
        .post(SWITCHES, &json!({ "claude": false, "codex": true }))
        .await;
    let unknown = client
        .post(
            SWITCHES,
            &json!({ "claude": true, "codex": true, "opencode": true, "pi": false }),
        )
        .await;

    assert_eq!((missing.status, unknown.status), (400, 400));

    let saved = client
        .post(
            SWITCHES,
            &json!({ "claude": true, "codex": false, "opencode": true }),
        )
        .await;

    assert_eq!(saved.status, 200);
    server.stop();

    let (server, _adapter) = start(dir.path());
    let reply: BackgroundTasksReply = server.client().get(SWITCHES).await.json();

    assert!((reply.claude, reply.codex, reply.opencode) == (true, false, true));
}
