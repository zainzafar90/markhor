#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::BlockKind;
use markhor_contract::handoff::SwitchKind;
use serde_json::json;

use support::flow::create_conversation;
use support::handoff::{dividers, pick, pick_fresh, say, start};

#[tokio::test]
async fn same_agent_fresh_session_starts_a_new_native_session_with_a_fresh_divider() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    assert_eq!(pick_fresh(&client, chat, "claude").await.status, 200);
    say(&client, chat, "two").await;

    let starts = agents.claude.starts();
    let found = dividers(&client, chat).await;
    let BlockKind::AgentSwitch { facts } = &found[0].kind else {
        panic!("not a divider");
    };

    assert!(!starts[1].resume);
    assert_ne!(starts[1].native_session_id, starts[0].native_session_id);
    assert_eq!(facts.switch_kind, SwitchKind::Fresh);
    assert!(starts[1].text.contains("User:\none"));
    server.stop();
}

#[tokio::test]
async fn a_chat_with_no_turns_changes_agent_without_a_hand_over() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let reply = pick(&client, chat, "codex").await;

    assert_eq!(reply.value()["switched"]["pending"], json!(null));
    say(&client, chat, "hello").await;
    assert_eq!(agents.codex.starts()[0].text, "hello");
    assert!(dividers(&client, chat).await.is_empty());
    server.stop();
}
