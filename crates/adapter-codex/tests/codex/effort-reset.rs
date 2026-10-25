use serde_json::Value;

use crate::fake_codex::{FAKE_THREAD, FakeCodex, collect, fake, fast_timeouts};

async fn resumed(fake: &FakeCodex, effort: Option<&str>) -> Vec<Value> {
    let mut request = fake.request(true, Some("gpt-5.5"));

    request.native_session_id.0 = FAKE_THREAD.into();
    request.controls.effort = effort.map(str::to_owned);

    let (_adapter, mut handle) = fake.start(fast_timeouts(), request);

    collect(&mut handle).await;

    fake.sent()
}

fn methods(sent: &[Value]) -> Vec<&str> {
    sent.iter()
        .map(|line| line["method"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn a_default_effort_replaces_the_persisted_one_with_the_models_default() {
    let fake = fake("turn", "text-turn.jsonl");

    fake.set_env("FAKE_CODEX_PERSISTED_EFFORT", "high");

    let sent = resumed(&fake, None).await;

    assert_eq!(
        methods(&sent),
        [
            "initialize",
            "initialized",
            "thread/resume",
            "config/read",
            "model/list",
            "turn/start"
        ]
    );
    assert!(sent[2]["params"].get("model").is_none(), "provider kept");
    assert_eq!(sent[5]["params"]["effort"], "low");
}

#[tokio::test]
async fn a_default_effort_prefers_the_configured_effort_over_the_models() {
    let fake = fake("turn", "text-turn.jsonl");

    fake.set_env("FAKE_CODEX_PERSISTED_EFFORT", "high");
    fake.set_env("FAKE_CODEX_CONFIG_EFFORT", "minimal");

    let sent = resumed(&fake, None).await;

    assert_eq!(
        methods(&sent),
        [
            "initialize",
            "initialized",
            "thread/resume",
            "config/read",
            "turn/start"
        ]
    );
    assert_eq!(sent[4]["params"]["effort"], "minimal");
}

#[tokio::test]
async fn no_persisted_effort_or_a_chosen_one_asks_nothing_extra() {
    for (persisted, chosen) in [(None, None), (Some("high"), Some("xhigh"))] {
        let fake = fake("turn", "text-turn.jsonl");

        if let Some(persisted) = persisted {
            fake.set_env("FAKE_CODEX_PERSISTED_EFFORT", persisted);
        }

        let sent = resumed(&fake, chosen).await;

        assert_eq!(
            methods(&sent),
            ["initialize", "initialized", "thread/resume", "turn/start"]
        );
        assert_eq!(
            sent[3]["params"].get("effort").and_then(Value::as_str),
            chosen
        );
    }
}
