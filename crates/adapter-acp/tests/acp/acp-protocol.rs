use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use markhor_contract::run_end::EndReason;
use serde_json::json;

use crate::fake_acp::{FakeAcp, ended, run_to_end, start};

#[tokio::test]
async fn initialize_declines_the_client_file_system_and_terminal() {
    let fake = FakeAcp::new(json!({ "prompt": [] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));

    run_to_end(&mut handle).await;

    let init = fake.received().remove(0);

    assert_eq!(init["method"], "initialize");
    assert_eq!(init["params"]["protocolVersion"], 1);
    assert_eq!(init["params"]["clientInfo"]["name"], "markhor");
    assert_eq!(
        init["params"]["clientCapabilities"]["fs"]["readTextFile"],
        false
    );
    assert_eq!(
        init["params"]["clientCapabilities"]["fs"]["writeTextFile"],
        false
    );
    assert_eq!(init["params"]["clientCapabilities"]["terminal"], false);
}

#[tokio::test]
async fn fs_and_terminal_requests_from_the_agent_get_method_not_found() {
    let fake = FakeAcp::new(json!({ "prompt": [
        { "request": { "method": "fs/read_text_file", "params": { "path": "/etc/passwd" } } },
        { "request": { "method": "terminal/create", "params": { "command": "ls" } } },
    ] }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));

    run_to_end(&mut handle).await;

    let refusals: Vec<i64> = fake
        .received()
        .iter()
        .filter(|message| message["id"] == 900 && message.get("method").is_none())
        .filter_map(|message| message["error"]["code"].as_i64())
        .collect();

    assert_eq!(refusals, [-32601, -32601]);
}

#[tokio::test]
async fn another_protocol_version_fails_the_turn_before_any_session_opens() {
    let fake = FakeAcp::new(json!({ "protocol_version": 2, "v2_shape": true }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let (status, error) = ended(&run_to_end(&mut handle).await);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.unwrap().contains("version 2"));
    assert_eq!(fake.methods(), ["initialize"]);
}

#[tokio::test]
async fn auth_required_ends_signed_out_lists_the_methods_and_never_calls_authenticate() {
    let fake = FakeAcp::new(json!({
        "auth_required_at": "session/new",
        "auth_methods": [
            { "id": "login", "name": "Log in", "type": "terminal", "args": ["auth", "login"] },
            { "id": "key", "name": "API key" },
        ],
    }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;
    let (status, error) = ended(&events);
    let error = error.unwrap();

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(events.contains(&AdapterEvent::EndReason(EndReason::SignedOut)));
    assert!(error.starts_with("Sign in to Fake."), "{error}");
    assert!(error.contains("Log in: run `"), "{error}");
    assert!(error.contains("auth login` in a terminal"), "{error}");
    assert!(error.contains("API key"), "{error}");
    assert!(!fake.methods().contains(&"authenticate".to_owned()));
}

#[tokio::test]
async fn an_agent_that_exits_before_it_answers_initialize_fails_the_turn_with_its_exit() {
    let fake = FakeAcp::new(json!({}));
    let mut spec = fake.spec();

    spec.command = "/usr/bin/false".into();
    spec.args.clear();

    let adapter = markhor_adapter_acp::AcpAdapter::new(spec, crate::fake_acp::fast()).unwrap();
    let mut handle = adapter.start_turn(fake.request("hi")).unwrap();
    let (status, error) = ended(&run_to_end(&mut handle).await);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.unwrap().contains("exited with status 1"));
}
