#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use zenro_contract::block::{BlockKind, ConversationList};
use zenro_contract::harness::Harness;
use zenro_contract::ids::{CommandId, ConversationId};

use support::bookmark::block_id;
use support::flow::{create_conversation, page};
use support::handoff::{dividers, pick, preview, say, start, transcript};
use support::rewind::{fork, rewind, shown, undo};

async fn agent_of(client: &support::client::Client, chat: ConversationId) -> Harness {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .iter()
        .find(|summary| summary.conversation_id == chat)
        .unwrap()
        .harness
}

#[tokio::test]
async fn rewinding_the_first_turn_after_a_switch_undoes_the_switch() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.track_native_turns();
    agents.codex.track_native_turns();
    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;

    let second = say(&client, chat, "two").await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(second),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(agent_of(&client, chat).await, Harness::Claude);
    assert_eq!(transcript(&client, chat).await, vec!["user:one".to_owned()]);

    let hidden: Vec<_> = page(&client, chat)
        .await
        .blocks
        .into_iter()
        .filter(|block| matches!(block.kind, BlockKind::AgentSwitch { .. }))
        .collect();

    assert!(
        hidden.iter().all(|block| block.rewound.is_some()),
        "the divider folds with its turn"
    );
    assert_eq!(preview(&client, chat).await["pending"], json!(null));
    say(&client, chat, "three").await;

    let resumed = agents.claude.starts().pop().unwrap();

    assert!(resumed.resume);
    assert_eq!(resumed.text, "three");
    assert_eq!(
        resumed.native_session_id,
        agents.claude.starts()[0].native_session_id
    );
    assert!(resumed.cut.is_none(), "claude never saw the rewound turn");
    assert!(agents.claude.cuts.queries().is_empty());
    server.stop();
}

#[tokio::test]
async fn undoing_a_rewind_across_a_switch_restores_the_agent_the_divider_and_the_session() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.track_native_turns();
    agents.codex.track_native_turns();
    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;

    let second = say(&client, chat, "two").await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(second),
        expected,
        None,
    )
    .await;
    let rewind_id = reply.value()["state"]["rewind_id"]
        .as_str()
        .unwrap()
        .to_owned();

    assert_eq!(undo(&client, chat, &rewind_id).await.status, 200);
    assert_eq!(agent_of(&client, chat).await, Harness::Codex);
    assert_eq!(
        transcript(&client, chat).await,
        vec![
            "user:one".to_owned(),
            "switch:codex:Switched".to_owned(),
            "user:two".to_owned(),
        ]
    );
    assert_eq!(dividers(&client, chat).await.len(), 1);
    say(&client, chat, "three").await;

    let resumed = agents.codex.starts().pop().unwrap();

    assert!(resumed.resume);
    assert_eq!(
        resumed.native_session_id,
        agents.codex.starts()[0].native_session_id
    );
    assert_eq!(resumed.text, "three");
    server.stop();
}

#[tokio::test]
async fn a_rewind_that_stays_on_the_same_agent_leaves_the_agent_alone() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.codex.track_native_turns();
    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    say(&client, chat, "two").await;

    let third = say(&client, chat, "three").await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(third),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(agent_of(&client, chat).await, Harness::Codex);
    assert_eq!(dividers(&client, chat).await.len(), 1);
    server.stop();
}

#[tokio::test]
async fn forking_from_a_turn_of_another_agent_forks_that_agents_session() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.track_native_turns();
    agents.codex.track_native_turns();

    let first = say(&client, chat, "one").await;

    pick(&client, chat, "codex").await;
    say(&client, chat, "two").await;

    let copy = ConversationId::new_v7();
    let reply = fork(&client, chat, copy, &block_id(first)).await;

    assert_eq!(reply.status, 201, "{}", reply.body);
    assert_eq!(agent_of(&client, copy).await, Harness::Claude);
    say(&client, copy, "in the fork").await;

    let forked = agents.claude.starts().pop().unwrap();
    let cut = forked.cut.unwrap();

    assert_eq!(forked.conversation_id, copy);
    assert_eq!(
        forked.native_session_id,
        agents.claude.starts()[0].native_session_id
    );
    assert_eq!(
        cut.drops_run, None,
        "the later turn is not in claude's session"
    );
    assert_eq!(
        cut.keep_until,
        Some(format!("fake-tail:{}", agents.claude.starts()[0].run_id))
    );
    assert_eq!(agents.claude.cuts.tails().len(), 1);
    assert!(agents.codex.cuts.tails().is_empty());
    server.stop();
}
