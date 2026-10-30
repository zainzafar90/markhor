use std::time::Duration;

use markhor_contract::adapter::TurnEndStatus;
use serde_json::json;

use crate::fake_acp::{FakeAcp, collect, ended, run_to_end, start};

#[tokio::test]
async fn another_sessions_mode_does_not_override_this_sessions_mode() {
    let fake = FakeAcp::new(json!({
        "models": { "current": "m1", "available": ["m1", "m2"] },
        "mode_on_set_model": "dont_ask",
        "mode_session": "someone-elses",
        "set_mode_error": true,
        "prompt": [{ "echo": true }],
    }));
    let mut request = fake.request("hi");

    request.model = Some("m2".to_owned());

    let (_adapter, mut handle) = start(&fake, request);
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert!(!fake.methods().contains(&"session/set_mode".to_owned()));
}

#[tokio::test]
async fn stop_during_setup_does_not_wait_for_the_remote_reply() {
    let fake = FakeAcp::new(json!({
        "models": { "current": "m1", "available": ["m1", "m2"] },
        "set_model_sleep": 60,
        "prompt": [],
    }));
    let mut request = fake.request("hi");

    request.model = Some("m2".to_owned());

    let (_adapter, mut handle) = start(&fake, request);

    tokio::time::timeout(Duration::from_secs(5), async {
        while !fake.methods().contains(&"session/set_model".to_owned()) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();

    handle.request_interrupt();

    let events = tokio::time::timeout(Duration::from_secs(3), collect(&mut handle))
        .await
        .expect("stop waited on the agent's setup reply");

    assert_eq!(ended(&events).0, TurnEndStatus::Interrupted);
    assert!(!fake.methods().contains(&"session/prompt".to_owned()));
}
