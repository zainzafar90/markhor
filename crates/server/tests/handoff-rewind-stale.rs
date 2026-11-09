#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::ConversationList;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{CommandId, ConversationId};
use serde_json::json;

use support::bookmark::block_id;
use support::flow::create_conversation;
use support::handoff::{pick, preview, say, start};
use support::rewind::{rewind, shown};

async fn agent_of(client: &support::client::Client, chat: ConversationId) -> Harness {
    let list: ConversationList = client.get("/v1/conversations").await.json();

    list.conversations
        .iter()
        .find(|summary| summary.conversation_id == chat)
        .unwrap()
        .harness
}

#[tokio::test]
async fn a_rewind_to_an_agent_whose_session_went_stale_starts_it_fresh_with_a_brief() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.track_native_turns();
    agents.codex.track_native_turns();
    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    say(&client, chat, "two").await;
    pick(&client, chat, "claude").await;

    let third = say(&client, chat, "three").await;

    pick(&client, chat, "codex").await;

    let fourth = say(&client, chat, "four").await;

    for turn in [fourth, third] {
        let expected = shown(&client, chat).await;
        let undone = rewind(
            &client,
            chat,
            CommandId::new_v7(),
            &block_id(turn),
            expected,
            None,
        )
        .await;

        assert_eq!(undone.status, 200, "{}", undone.body);
    }

    assert_eq!(agent_of(&client, chat).await, Harness::Codex);

    let pending = preview(&client, chat).await["pending"].clone();

    assert_eq!(pending["kind"], json!("started_fresh"));
    assert_eq!(pending["resumes"], json!(false));
    say(&client, chat, "five").await;

    let fresh = agents.codex.starts().pop().unwrap();

    assert!(!fresh.resume);
    assert_ne!(
        fresh.native_session_id,
        agents.codex.starts()[0].native_session_id
    );
    assert!(fresh.text.contains("User:\none"));
    assert!(fresh.text.contains("User:\ntwo"));
    assert!(!fresh.text.contains("User:\nthree"));
    assert!(!fresh.text.contains("User:\nfour"));
    assert!(fresh.text.ends_with("\n\nfive"));
    server.stop();
}
