#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::BlockKind;
use markhor_contract::handoff::SwitchKind;
use markhor_contract::ids::CommandId;
use serde_json::json;

use support::bookmark::block_id;
use support::flow::create_conversation;
use support::handoff::{brief_of, dividers, pick, preview, say, scripted_reply, start, transcript};
use support::rewind::{rewind, shown};

#[tokio::test]
async fn switching_back_resumes_the_old_session_and_sends_only_the_turns_it_missed() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.push_script(scripted_reply("reply one"));
    agents.codex.push_script(scripted_reply("reply two"));
    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    say(&client, chat, "two").await;

    let back = pick(&client, chat, "claude").await.value();

    assert_eq!(back["switched"]["pending"]["resumes"], json!(true));
    say(&client, chat, "three").await;

    let starts = agents.claude.starts();
    let resumed = starts.last().unwrap();

    assert!(resumed.resume);
    assert_eq!(resumed.native_session_id, starts[0].native_session_id);
    assert!(
        resumed
            .text
            .starts_with("Since you last ran, in this chat:")
    );
    assert!(resumed.text.contains("User:\ntwo"));
    assert!(resumed.text.contains("Assistant:\nreply two"));
    assert!(!resumed.text.contains("User:\none"));
    assert!(resumed.text.ends_with("\n\nthree"));
    server.stop();
}

#[tokio::test]
async fn the_delta_divider_names_the_switch_and_holds_the_delta_brief() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.codex.push_script(scripted_reply("reply two"));
    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;
    say(&client, chat, "two").await;
    pick(&client, chat, "claude").await;
    say(&client, chat, "three").await;

    let found = dividers(&client, chat).await;

    assert_eq!(found.len(), 2);

    let delta = brief_of(&client, &found[1]).await.unwrap();

    assert!(delta.starts_with("Since you last ran"));
    assert!(!delta.contains("User:\none"));
    assert_eq!(
        transcript(&client, chat).await,
        vec![
            "user:one".to_owned(),
            "switch:codex:Switched".to_owned(),
            "user:two".to_owned(),
            "switch:claude:Switched".to_owned(),
            "user:three".to_owned(),
        ]
    );
    server.stop();
}

#[tokio::test]
async fn a_session_that_saw_a_rewound_turn_starts_fresh_with_a_full_brief_and_says_so() {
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
    let undone = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(second),
        expected,
        None,
    )
    .await;

    assert_eq!(undone.status, 200, "{}", undone.body);

    let again = pick(&client, chat, "codex").await.value();

    assert_eq!(again["switched"]["pending"]["kind"], json!("started_fresh"));
    assert_eq!(again["switched"]["pending"]["resumes"], json!(false));
    assert!(
        preview(&client, chat).await["brief"]["text"]
            .as_str()
            .unwrap()
            .starts_with("Earlier conversation in this chat with Claude Code")
    );
    say(&client, chat, "two again").await;

    let fresh = agents.codex.starts().pop().unwrap();
    let found = dividers(&client, chat).await;
    let BlockKind::AgentSwitch { facts } = &found.last().unwrap().kind else {
        panic!("not a divider");
    };

    assert!(!fresh.resume);
    assert_ne!(
        fresh.native_session_id,
        agents.codex.starts()[0].native_session_id
    );
    assert!(fresh.text.contains("User:\none"));
    assert!(!fresh.text.contains("User:\ntwo\n"));
    assert_eq!(facts.switch_kind, SwitchKind::StartedFresh);
    server.stop();
}

#[tokio::test]
async fn a_chat_that_never_changes_agent_resumes_its_session_with_the_plain_message_and_no_dividers()
 {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    say(&client, chat, "two").await;

    let starts = agents.claude.starts();

    assert!(starts[1].resume);
    assert_eq!(starts[1].native_session_id, starts[0].native_session_id);
    assert_eq!(starts[1].text, "two");
    assert!(dividers(&client, chat).await.is_empty());
    server.stop();
}
