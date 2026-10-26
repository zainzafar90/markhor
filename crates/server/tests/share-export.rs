#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use serde_json::json;
use zenro_adapter_fake::{Barriers, FakeAdapter, Script};
use zenro_contract::command::CommandStatus;
use zenro_contract::ids::CommandId;
use zenro_contract::share::ShareBody;

use support::approval::{ask, wait_approval};
use support::bookmark::{block_id, chat_with_turns};
use support::flow::{create_conversation, send, send_new, wait_status};
use support::rewind::{rewind, shown};
use support::server::TestServer;
use support::share::{markdown, request, share};

fn reply_script(text: &str) -> Script {
    Script::new()
        .session()
        .reasoning("the drain races the clock")
        .text(text)
        .tool_call("t1", "Bash", r#"{"command":"cargo test flaky"}"#)
        .tool_result("t1", false, "test flaky_drain ... ok")
        .completed()
}

#[tokio::test]
async fn an_export_has_turns_agent_and_one_line_tool_steps_but_no_ids_or_hidden_parts() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(reply_script("It was the clock."));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "why is it flaky").await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    let export = share(&client, chat, &request("markdown")).await;
    let text = markdown(&export);

    assert!(text.starts_with("# "), "{text}");
    assert!(text.contains("## You · "), "{text}");
    assert!(text.contains("> why is it flaky\n"), "{text}");
    assert!(text.contains("**Fake agent · "), "{text}");
    assert!(text.contains("- Ran `cargo test flaky`\n"), "{text}");
    assert!(text.contains("It was the clock."), "{text}");
    assert!(!text.contains("races the clock"), "thinking is off");
    assert!(!text.contains("flaky_drain"), "tool output is off");
    assert!(!text.contains(&chat.to_string()) && !text.contains(&command.to_string()));
    assert_eq!(export.bytes as usize, text.len());
    assert_eq!(export.hidden, 0);
}

#[tokio::test]
async fn thinking_and_tool_output_come_in_only_when_asked() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(reply_script("done"));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let command = send_new(&client, chat, "go").await;
    let mut body = request("markdown");

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    body["include"]["thinking"] = json!(true);
    body["include"]["tool_output"] = json!(true);

    let export = share(&client, chat, &body).await;
    let text = markdown(&export);

    assert!(text.contains("> the drain races the clock"), "{text}");
    assert!(text.contains("  test flaky_drain ... ok\n"), "{text}");
}

#[tokio::test]
async fn seeded_keys_tokens_bearer_headers_and_home_paths_are_hidden_and_counted() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let home = std::env::var("HOME").unwrap();

    adapter.push_script(reply_script("Use ghp_abcDEF1234567890xyz1234 now"));

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let prompt = format!(
        "key sk-ant-api03-abcdefghijklmnopqrstuvwx\nAuthorization: Bearer abc.def.ghi\nsee {home}/projects/app"
    );
    let command = send_new(&client, chat, &prompt).await;

    wait_status(&client, chat, command, CommandStatus::Completed).await;

    for format in ["markdown", "html"] {
        let export = share(&client, chat, &request(format)).await;
        let everything = match &export.body {
            ShareBody::Markdown { text } => text.clone(),
            ShareBody::Items { items } => format!("{items:?}"),
        };

        for secret in ["sk-ant-api03", "ghp_abc", "abc.def.ghi", &home] {
            assert!(!everything.contains(secret), "{format} leaked {secret}");
        }

        assert!(everything.contains("~/projects/app"), "{format}");
        assert_eq!(export.hidden, 5, "{format}: key, bearer x2, token, header");
    }
}

#[tokio::test]
async fn rewound_turns_never_appear() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let (chat, commands) = chat_with_turns(&client, 3).await;
    let expected = shown(&client, chat).await;
    let reply = rewind(
        &client,
        chat,
        CommandId::new_v7(),
        &block_id(commands[1]),
        expected,
        None,
    )
    .await;

    assert_eq!(reply.status, 200, "{}", reply.body);

    let export = share(&client, chat, &request("markdown")).await;
    let text = markdown(&export);

    assert!(text.contains("prompt 0"));
    assert!(
        !text.contains("prompt 1") && !text.contains("prompt 2"),
        "{text}"
    );
    assert_eq!(export.turns, 1);
}

#[tokio::test]
async fn queued_messages_never_appear() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .delay_ms(700)
            .text("slow")
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;
    let (one, two) = (CommandId::new_v7(), CommandId::new_v7());

    assert_eq!(send(&client, chat, one, "first").await.status, 201);
    wait_status(&client, chat, one, CommandStatus::Running).await;

    assert_eq!(send(&client, chat, two, "still waiting").await.status, 201);

    let export = share(&client, chat, &request("markdown")).await;
    let text = markdown(&export);

    assert!(text.contains("> first"), "{text}");
    assert!(!text.contains("still waiting"), "{text}");
}

#[tokio::test]
async fn approval_requests_never_appear() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());

    adapter.push_script(
        Script::new()
            .session()
            .text("before the ask")
            .approval_unanswered(ask("a1")),
    );

    let server = TestServer::start(dir.path(), adapter);
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_new(&client, chat, "touch a file").await;
    wait_approval(&client, chat).await;

    let export = share(&client, chat, &request("markdown")).await;
    let text = markdown(&export);

    assert!(text.contains("before the ask"), "{text}");
    assert!(!text.contains("zenro-approval-test"), "{text}");
}
