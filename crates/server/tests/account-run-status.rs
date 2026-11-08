#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Script, Step};
use markhor_contract::adapter::{AdapterEvent, TurnEndStatus};
use markhor_contract::block::BlockKind;
use markhor_contract::command::CommandStatus;
use markhor_contract::run_end::EndReason;
use serde_json::json;
use support::accounts::{added, chat_on, pick_account, start};
use support::flow::{journal, of_type, page, send_new, wait_status};

#[tokio::test]
async fn a_limit_end_names_the_account_the_run_used_after_the_chat_moves_on() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let chat = chat_on(&client, "claude", id).await;

    world.claude.push_script(
        Script::new()
            .session()
            .step(Step::Emit(AdapterEvent::EndReason(EndReason::UsageLimit)))
            .end(TurnEndStatus::Failed, Some("Usage limit reached")),
    );

    let command = send_new(&client, chat, "hello").await;

    wait_status(&client, chat, command, CommandStatus::Failed).await;
    assert_eq!(
        pick_account(&client, chat, "claude", None).await.status,
        200
    );

    let ended = page(&client, chat)
        .await
        .blocks
        .into_iter()
        .find_map(|block| match block.kind {
            BlockKind::RunStatus { account, .. } => Some(account),
            _ => None,
        });
    let events = journal(&client).await;
    let event = serde_json::to_value(of_type(&events, "run.ended")[0]).unwrap();

    assert_eq!(
        ended.unwrap().map(|found| found.to_string()).as_deref(),
        Some(id)
    );
    assert_eq!(event["data"]["account"], json!(id));
    world.server.stop();
}

#[tokio::test]
async fn a_run_on_the_default_account_carries_none() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let chat = support::flow::create_conversation(&client).await;

    support::accounts::say(&client, chat, "hello").await;

    let events = journal(&client).await;
    let event = serde_json::to_value(of_type(&events, "run.ended")[0]).unwrap();

    assert!(event["data"].get("account").is_none());
    world.server.stop();
}
