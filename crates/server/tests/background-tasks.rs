#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::adapter::AdapterNote;
use markhor_contract::background_task::MAX_LISTED_TASKS;
use markhor_contract::block::ConversationStatus;
use markhor_contract::command::CommandStatus;
use serde_json::json;
use support::background::{chat_that_ran, start, task, tasks_note, tell, until};
use support::flow::{send_new, wait_status};
use support::outcome::summary;

#[tokio::test]
async fn a_list_note_shows_in_the_summary_and_an_empty_one_clears_it() {
    let dir = tempfile::tempdir().unwrap();
    let (server, adapter) = start(dir.path());
    let client = server.client();
    let chat = chat_that_ran(&client).await;

    tasks_note(&adapter, chat, 2).await;

    let shown = until(&client, chat, |item| item.background_task_count == 2).await;

    assert_eq!(shown.background_tasks, vec![task(0), task(1)]);
    assert_eq!(shown.status, ConversationStatus::Idle);

    tasks_note(&adapter, chat, 0).await;

    let cleared = until(&client, chat, |item| item.background_task_count == 0).await;

    assert!(cleared.background_tasks.is_empty());
}

#[tokio::test]
async fn more_than_twenty_tasks_list_twenty_and_report_the_full_count() {
    let dir = tempfile::tempdir().unwrap();
    let (server, adapter) = start(dir.path());
    let client = server.client();
    let chat = chat_that_ran(&client).await;

    tasks_note(&adapter, chat, 27).await;

    let shown = until(&client, chat, |item| item.background_task_count == 27).await;

    assert_eq!(shown.background_tasks.len(), MAX_LISTED_TASKS);
    assert_eq!(shown.background_tasks[19], task(19));
}

#[tokio::test]
async fn an_awake_agent_reads_as_working_with_no_command_or_queue() {
    let dir = tempfile::tempdir().unwrap();
    let (server, adapter) = start(dir.path());
    let client = server.client();
    let chat = chat_that_ran(&client).await;
    let awake = |awake| AdapterNote::Awake {
        conversation_id: chat,
        awake,
    };

    tell(&adapter, awake(true)).await;

    let working = until(&client, chat, |item| {
        item.status == ConversationStatus::Running
    })
    .await;

    assert_eq!(working.queue_paused_reason, None);
    assert_eq!(working.attention, None);

    tell(&adapter, awake(false)).await;
    until(&client, chat, |item| {
        item.status == ConversationStatus::Idle
    })
    .await;
}

#[tokio::test]
async fn a_message_sent_while_awake_runs_and_ends_the_awake_state() {
    let dir = tempfile::tempdir().unwrap();
    let (server, adapter) = start(dir.path());
    let client = server.client();
    let chat = chat_that_ran(&client).await;

    adapter.push_script(markhor_adapter_fake::Script::new().session().completed());
    tell(
        &adapter,
        AdapterNote::Awake {
            conversation_id: chat,
            awake: true,
        },
    )
    .await;
    tasks_note(&adapter, chat, 1).await;
    until(&client, chat, |item| item.background_task_count == 1).await;

    let command = send_new(&client, chat, "go").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let after = summary(&client, chat).await;

    assert_eq!(after.status, ConversationStatus::Idle);
}

#[tokio::test]
async fn releasing_the_agent_clears_its_list() {
    let dir = tempfile::tempdir().unwrap();
    let (server, adapter) = start(dir.path());
    let client = server.client();
    let chat = chat_that_ran(&client).await;
    tasks_note(&adapter, chat, 3).await;
    until(&client, chat, |item| item.background_task_count == 3).await;

    let off = client
        .post(
            "/v1/settings/warm-chats",
            &json!({ "enabled": false, "cap": "two" }),
        )
        .await;

    assert_eq!(off.status, 200);

    let cleared = until(&client, chat, |item| item.background_task_count == 0).await;

    assert!(cleared.background_tasks.is_empty());
}

#[tokio::test]
async fn a_restart_starts_with_no_lists_and_nobody_awake() {
    let dir = tempfile::tempdir().unwrap();
    let (server, adapter) = start(dir.path());
    let client = server.client();
    let chat = chat_that_ran(&client).await;

    tasks_note(&adapter, chat, 2).await;
    tell(
        &adapter,
        AdapterNote::Awake {
            conversation_id: chat,
            awake: true,
        },
    )
    .await;
    until(&client, chat, |item| item.background_task_count == 2).await;
    server.stop();

    let (server, _adapter) = start(dir.path());
    let after = summary(&server.client(), chat).await;

    assert_eq!(after.background_task_count, 0);
    assert_eq!(after.status, ConversationStatus::Idle);
}
