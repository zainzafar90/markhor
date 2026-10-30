#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::{BlockKind, ConversationList};
use serde_json::json;
use support::accounts::{added, pick_account, say, start};
use support::flow::create_conversation;
use support::handoff::{dividers, scripted_reply};

#[tokio::test]
async fn a_chat_with_no_account_spawns_with_no_config_folder() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "hello").await;

    let starts = world.claude.starts();

    assert_eq!(starts.len(), 1);
    assert_eq!(starts[0].spawn.config_dir, None);
    world.server.stop();
}

#[tokio::test]
async fn a_chat_on_an_account_spawns_pointed_at_that_accounts_folder() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let chat = create_conversation(&client).await;
    let picked = pick_account(&client, chat, "claude", Some(id)).await;

    assert_eq!(picked.status, 200, "{}", picked.body);
    assert_eq!(picked.value()["switched"]["agent"]["account"], json!(id));

    say(&client, chat, "hello").await;

    let starts = world.claude.starts();

    assert_eq!(
        starts[0].spawn.config_dir,
        Some(std::path::PathBuf::from(
            account["folder"].as_str().unwrap()
        ))
    );
    assert!(dividers(&client, chat).await.is_empty());

    let list: ConversationList = client.get("/v1/conversations").await.json();

    assert_eq!(
        list.conversations[0].account_id.map(|id| id.to_string()),
        Some(id.to_owned())
    );
    world.server.stop();
}

#[tokio::test]
async fn changing_the_account_mid_chat_starts_a_fresh_seeded_session_under_a_labelled_divider() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Personal").await;
    let id = account["account_id"].as_str().unwrap();
    let chat = create_conversation(&client).await;

    say(&client, chat, "first on default").await;

    let picked = pick_account(&client, chat, "claude", Some(id)).await;

    assert_eq!(picked.status, 200, "{}", picked.body);
    assert_eq!(world.claude.starts().len(), 1);

    say(&client, chat, "now on personal").await;

    let starts = world.claude.starts();
    let second = &starts[1];

    assert_eq!(starts[0].spawn.config_dir, None);
    assert_eq!(
        second
            .spawn
            .config_dir
            .as_deref()
            .map(|p| p.display().to_string()),
        account["folder"].as_str().map(str::to_owned)
    );
    assert!(!second.resume);
    assert_ne!(second.native_session_id, starts[0].native_session_id);
    assert!(second.text.contains("User:\nfirst on default"));
    assert!(second.text.ends_with("now on personal"));

    let found = dividers(&client, chat).await;

    assert_eq!(found.len(), 1);

    let BlockKind::AgentSwitch { facts } = &found[0].kind else {
        panic!("not a divider");
    };

    assert_eq!(facts.account.as_deref(), Some("Personal"));
    world.server.stop();
}

#[tokio::test]
async fn going_back_to_the_first_account_resumes_its_own_session_with_only_the_missed_turns() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Personal").await;
    let id = account["account_id"].as_str().unwrap();
    let chat = create_conversation(&client).await;

    world.claude.push_script(scripted_reply("reply one"));
    world.claude.push_script(scripted_reply("reply two"));
    say(&client, chat, "one").await;
    pick_account(&client, chat, "claude", Some(id)).await;
    say(&client, chat, "two").await;

    let back = pick_account(&client, chat, "claude", None).await;

    assert_eq!(back.status, 200, "{}", back.body);

    say(&client, chat, "three").await;

    let starts = world.claude.starts();
    let last = starts.last().unwrap();

    assert_eq!(starts.len(), 3);
    assert_eq!(last.spawn.config_dir, None);
    assert!(last.resume);
    assert_eq!(last.native_session_id, starts[0].native_session_id);
    assert!(last.text.contains("Since you last ran"));
    assert!(last.text.contains("User:\ntwo"));
    assert!(!last.text.contains("User:\none"));
    world.server.stop();
}

#[tokio::test]
async fn picking_an_account_that_is_unknown_or_belongs_to_another_agent_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let codex_account = added(&client, "codex", "Personal").await;
    let chat = create_conversation(&client).await;

    let wrong_agent = pick_account(
        &client,
        chat,
        "claude",
        codex_account["account_id"].as_str(),
    )
    .await;
    let unknown = pick_account(
        &client,
        chat,
        "claude",
        Some("01920000-0000-7000-8000-0000000000ff"),
    )
    .await;

    assert_eq!(wrong_agent.status, 400, "{}", wrong_agent.body);
    assert_eq!(unknown.status, 404, "{}", unknown.body);
    world.server.stop();
}

#[tokio::test]
async fn a_chat_forked_from_an_account_turn_keeps_that_account() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();
    let account = added(&client, "claude", "Work").await;
    let id = account["account_id"].as_str().unwrap();
    let chat = support::accounts::chat_on(&client, "claude", id).await;

    say(&client, chat, "one").await;

    let forked = support::accounts::fork_first_turn(&client, chat).await;
    let list: ConversationList = client.get("/v1/conversations").await.json();
    let copy = list
        .conversations
        .iter()
        .find(|summary| summary.conversation_id == forked)
        .unwrap();

    assert_eq!(
        copy.account_id.map(|id| id.to_string()),
        Some(id.to_owned())
    );
    world.server.stop();
}
