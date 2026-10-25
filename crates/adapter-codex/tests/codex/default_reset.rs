use serde_json::Value;
use zenro_contract::adapter::AdapterEvent;

use crate::fake_codex::{FakeCodex, collect, fake, fast_timeouts};

async fn turn(fake: &FakeCodex, resume: bool, model: Option<&str>) -> (Vec<Value>, String) {
    let before = fake.log.join("stdin").exists().then(|| fake.sent().len());
    let mut request = fake.request(resume, model);

    request.native_session_id.0 = "019a0000-0000-7000-8000-00000000c0de".into();

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);
    let events = collect(&mut handle).await;
    let started = events.iter().find_map(|event| match event {
        AdapterEvent::SessionStarted { model, .. } => Some(model.clone()),
        _ => None,
    });

    (fake.sent().split_off(before.unwrap_or(0)), started.unwrap())
}

fn methods(sent: &[Value]) -> Vec<&str> {
    sent.iter()
        .map(|line| line["method"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn explicit_then_default_resumes_on_the_listed_default_not_the_persisted_model() {
    let fake = fake("turn", "text-turn.jsonl");
    let (first, first_model) = turn(&fake, false, Some("gpt-5.5")).await;

    fake.set_env("FAKE_CODEX_PERSISTED_MODEL", "gpt-5.5");

    let (resumed, resumed_model) = turn(&fake, true, None).await;

    assert_eq!(first[3]["params"]["model"], "gpt-5.5");
    assert_eq!(first_model, "gpt-5.5");
    assert_eq!(
        methods(&resumed),
        [
            "initialize",
            "initialized",
            "config/read",
            "model/list",
            "thread/resume",
            "turn/start"
        ]
    );
    assert_eq!(resumed[4]["params"]["model"], "gpt-5.5-codex");
    assert_eq!(resumed[5]["params"]["model"], "gpt-5.5-codex");
    assert_eq!(resumed_model, "gpt-5.5-codex");
}

#[tokio::test]
async fn a_default_resume_prefers_the_configured_model_over_the_listed_default() {
    let fake = fake("turn", "text-turn.jsonl");

    fake.set_env("FAKE_CODEX_PERSISTED_MODEL", "gpt-5.5");
    fake.set_env("FAKE_CODEX_CONFIG_MODEL", "o4-mini");

    let (resumed, model) = turn(&fake, true, None).await;

    assert_eq!(
        methods(&resumed),
        [
            "initialize",
            "initialized",
            "config/read",
            "thread/resume",
            "turn/start"
        ]
    );
    assert_eq!(resumed[2]["params"]["cwd"], fake.cwd.display().to_string());
    assert_eq!(resumed[3]["params"]["model"], "o4-mini");
    assert_eq!(model, "o4-mini");
}

#[tokio::test]
async fn a_fresh_default_thread_asks_nothing_extra() {
    let fake = fake("turn", "text-turn.jsonl");
    let (sent, model) = turn(&fake, false, None).await;

    assert_eq!(
        methods(&sent),
        ["initialize", "initialized", "thread/start", "turn/start"]
    );
    assert!(sent[3]["params"].get("model").is_none());
    assert_eq!(model, "gpt-5.5-codex");
}

#[tokio::test]
async fn an_explicit_resume_keeps_persisted_provider_and_effort_by_sending_no_resume_model() {
    let fake = fake("turn", "text-turn.jsonl");

    fake.set_env("FAKE_CODEX_PERSISTED_MODEL", "gpt-5.5");
    fake.set_env("FAKE_CODEX_PERSISTED_SETTINGS", "provider-a/high");
    fake.set_env("FAKE_CODEX_CONFIG_SETTINGS", "provider-b/medium");

    let (resumed, model) = turn(&fake, true, Some("gpt-5.5")).await;

    assert_eq!(
        methods(&resumed),
        ["initialize", "initialized", "thread/resume", "turn/start"]
    );
    assert!(resumed[2]["params"].get("model").is_none());
    assert_eq!(resumed[3]["params"]["model"], "gpt-5.5");
    assert_eq!(fake.logged("resumed-settings").trim(), "provider-a/high");
    assert_eq!(model, "gpt-5.5");
}
