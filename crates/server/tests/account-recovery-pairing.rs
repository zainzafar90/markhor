#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::Script;
use markhor_contract::adapter::TurnEndStatus;
use markhor_contract::command::CommandStatus;
use markhor_contract::ids::CommandId;

use support::accounts::{added, chat_on, pick_account, start, start_with};
use support::control::resume;
use support::flow::{create_conversation, queue_next, send_new, wait_status};
use support::recovery::{hanging_prompt, wait_reconciled};

#[tokio::test]
async fn work_queued_on_claude_then_run_on_a_codex_account_is_checked_by_codex_in_that_folder() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "codex", "Work").await;
    let chat = create_conversation(&client).await;

    world.claude.push_script(
        Script::new()
            .session()
            .end(TurnEndStatus::Failed, Some("boom")),
    );

    let failed = send_new(&client, chat, "fails").await;

    wait_status(&client, chat, failed, CommandStatus::Failed).await;

    let queued = CommandId::new_v7();
    let reply = client
        .post(
            &format!("/v1/conversations/{chat}/commands"),
            &queue_next(queued, &hanging_prompt("unknown", false)),
        )
        .await;

    assert_eq!(reply.status, 201, "{}", reply.body);

    let id = account["account_id"].as_str().unwrap();
    let picked = pick_account(&client, chat, "codex", Some(id)).await;

    assert_eq!(picked.status, 200, "{}", picked.body);
    assert_eq!(resume(&client, chat).await, 200);
    wait_status(&client, chat, queued, CommandStatus::Running).await;
    world.server.crash();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());

    wait_reconciled(&again.server.client()).await;

    let asked = world.codex.reconciles();

    assert!(world.claude.reconciles().is_empty(), "claude never ran it");
    assert_eq!(asked.len(), 1);
    assert_eq!(
        asked[0]
            .config_dir
            .as_deref()
            .map(|dir| dir.display().to_string()),
        account["folder"].as_str().map(str::to_owned)
    );
    again.server.stop();
}

#[tokio::test]
async fn a_run_whose_account_folder_is_gone_stays_unknown_instead_of_being_asked_about() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let chat = chat_on(&client, "claude", account["account_id"].as_str().unwrap()).await;
    let command = send_new(&client, chat, &hanging_prompt("unknown", false)).await;

    wait_status(&client, chat, command, CommandStatus::Running).await;
    world.server.crash();
    std::fs::remove_dir_all(account["folder"].as_str().unwrap()).unwrap();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());
    let client = again.server.client();

    wait_status(&client, chat, command, CommandStatus::DispatchUnknown).await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(
        world.claude.reconciles().is_empty(),
        "an unreadable folder cannot prove the run never started"
    );
    wait_status(&client, chat, command, CommandStatus::DispatchUnknown).await;
    again.server.stop();
}
