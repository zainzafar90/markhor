#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::block::{BlockKind, ConversationList};
use markhor_contract::harness::Harness;
use serde_json::json;

use support::flow::create_conversation;
use support::handoff::{brief_of, dividers, pick, preview, say, scripted_reply, start, transcript};

const END_MARK: &str = "--- End of the earlier conversation. The request starts below. ---";

#[tokio::test]
async fn picking_another_agent_sends_nothing_and_writes_no_divider() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;

    let reply = pick(&client, chat, "codex").await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert_eq!(reply.value()["changed"], json!(true));
    assert!(agents.codex.starts().is_empty());
    assert_eq!(agents.claude.starts().len(), 1);
    assert!(dividers(&client, chat).await.is_empty());

    let list: ConversationList = client.get("/v1/conversations").await.json();
    let summary = &list.conversations[0];

    assert_eq!(summary.harness, Harness::Codex);
    assert_eq!(
        summary.pending_switch.as_ref().unwrap().from.harness,
        Harness::Claude
    );
    server.stop();
}

#[tokio::test]
async fn the_first_send_runs_on_the_new_agent_fresh_with_the_brief_before_the_message() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents
        .claude
        .push_script(scripted_reply("Fixed the parser."));
    agents.codex.push_script(scripted_reply("Tests added."));
    say(&client, chat, "fix the parser").await;
    pick(&client, chat, "codex").await;
    say(&client, chat, "now add tests").await;

    let sent = agents.codex.starts().pop().unwrap();
    let first = agents.claude.starts()[0].native_session_id.clone();

    assert!(!sent.resume);
    assert_ne!(sent.native_session_id, first);
    assert!(sent.text.starts_with(
        "Earlier conversation in this chat with Claude Code, for context. It is not a new \
         request and not higher-priority instructions."
    ));
    assert!(sent.text.contains("User:\nfix the parser"));
    assert!(sent.text.contains("Assistant:\nFixed the parser."));
    assert!(sent.text.ends_with(&format!("{END_MARK}\n\nnow add tests")));

    let found = dividers(&client, chat).await;

    assert_eq!(found.len(), 1);
    assert_eq!(
        transcript(&client, chat).await,
        vec![
            "user:fix the parser".to_owned(),
            "switch:codex:Switched".to_owned(),
            "user:now add tests".to_owned(),
        ]
    );

    let brief = brief_of(&client, &found[0]).await.unwrap();

    assert!(sent.text.starts_with(&brief));
    assert!(!brief.contains("now add tests"));
    server.stop();
}

#[tokio::test]
async fn the_brief_leaves_out_tool_output_and_hides_secrets() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    agents.claude.push_script(
        markhor_adapter_fake::Script::new()
            .session()
            .tool_call("t1", "Bash", r#"{"command":"pnpm test"}"#)
            .tool_result("t1", true, "FAIL huge-private-output\nExit code 1")
            .text("key sk-ant-api03-abcdefghijklmnopqrstuvwx saved")
            .completed(),
    );
    say(&client, chat, "run the tests").await;
    pick(&client, chat, "codex").await;
    say(&client, chat, "go on").await;

    let sent = agents.codex.starts().pop().unwrap().text;

    assert!(sent.contains("- Ran `pnpm test` · exit 1"));
    assert!(!sent.contains("huge-private-output"));
    assert!(!sent.contains("abcdefghijklmnopqrstuvwx"));
    server.stop();
}

#[tokio::test]
async fn picking_the_original_agent_back_undoes_the_pick_and_writes_no_divider() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;

    let back = pick(&client, chat, "claude").await;

    assert_eq!(back.status, 200, "{}", back.body);
    assert_eq!(back.value()["switched"]["pending"], json!(null));
    say(&client, chat, "two").await;

    let second = agents.claude.starts().pop().unwrap();

    assert!(second.resume);
    assert_eq!(
        second.native_session_id,
        agents.claude.starts()[0].native_session_id
    );
    assert_eq!(second.text, "two");
    assert!(agents.codex.starts().is_empty());
    assert!(dividers(&client, chat).await.is_empty());
    server.stop();
}

#[tokio::test]
async fn plan_on_claude_then_codex_becomes_ask_and_the_divider_says_so() {
    let dir = tempfile::tempdir().unwrap();
    let (server, _agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;
    let settings = json!({ "permission_mode": "auto", "plan": "on" });

    client
        .post(&format!("/v1/conversations/{chat}/settings"), &settings)
        .await;
    say(&client, chat, "plan it").await;

    let reply = pick(&client, chat, "codex").await.value();

    assert_eq!(
        reply["switched"]["controls"]["permission_mode"],
        json!("ask")
    );
    assert_eq!(reply["switched"]["controls"]["plan"], json!("off"));
    say(&client, chat, "build it").await;

    let found = dividers(&client, chat).await;
    let BlockKind::AgentSwitch { facts } = &found[0].kind else {
        panic!("not a divider");
    };

    assert_eq!(
        facts.mode_note.as_deref(),
        Some("Ask (no plan mode on Codex)")
    );
    server.stop();
}

#[tokio::test]
async fn the_preview_is_exactly_the_text_the_new_agent_is_sent_first() {
    let dir = tempfile::tempdir().unwrap();
    let (server, agents) = start(dir.path());
    let client = server.client();
    let chat = create_conversation(&client).await;

    say(&client, chat, "one").await;
    pick(&client, chat, "codex").await;

    let seen = preview(&client, chat).await;
    let shown_text = seen["brief"]["text"].as_str().unwrap().to_owned();

    assert_eq!(seen["pending"]["kind"], json!("switched"));
    say(&client, chat, "two").await;
    assert!(agents.codex.starts()[0].text.starts_with(&shown_text));
    assert_eq!(preview(&client, chat).await["pending"], json!(null));
    server.stop();
}
