#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::command::CommandStatus;
use support::accounts::{added, chat_on, start, start_with};
use support::flow::{create_conversation, send_new, wait_status};
use support::recovery::{hanging_prompt, wait_reconciled};

#[tokio::test]
async fn a_run_cut_off_on_an_account_is_checked_in_that_accounts_folder_not_the_default() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let chat = chat_on(&client, "claude", account["account_id"].as_str().unwrap()).await;
    let command = send_new(&client, chat, &hanging_prompt("unknown", false)).await;

    wait_status(&client, chat, command, CommandStatus::Running).await;
    world.server.crash();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());

    wait_reconciled(&again.server.client()).await;

    let asked = world.claude.reconciles();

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
async fn a_run_cut_off_with_no_account_is_checked_where_it_always_was() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, &hanging_prompt("unknown", false)).await;

    wait_status(&client, chat, command, CommandStatus::Running).await;
    world.server.crash();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());

    wait_reconciled(&again.server.client()).await;

    assert_eq!(world.claude.reconciles()[0].config_dir, None);
    again.server.stop();
}
