#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Script};
use markhor_contract::command::CommandStatus;
use markhor_contract::share::ShareBody;
use serde_json::json;

use support::flow::{create_conversation, send_new, wait_status};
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
