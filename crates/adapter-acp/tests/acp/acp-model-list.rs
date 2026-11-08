use std::time::Duration;

use markhor_contract::adapter::Adapter;
use serde_json::json;
use tokio::time::timeout;

use crate::fake_acp::FakeAcp;

async fn list(fake: &FakeAcp) -> Vec<String> {
    let reply = fake.adapter().probe_models(&fake.cwd);
    let probed = timeout(Duration::from_secs(20), reply)
        .await
        .unwrap()
        .unwrap()
        .unwrap();

    probed.models.into_iter().map(|model| model.id).collect()
}

#[tokio::test]
async fn the_list_session_is_closed_when_the_agent_can_close_sessions() {
    let fake = FakeAcp::new(json!({
        "close": true,
        "models": { "current": "m1", "available": ["m1", "m2"] },
    }));

    assert_eq!(list(&fake).await, ["m1", "m2"]);
    assert_eq!(
        fake.methods(),
        ["initialize", "session/new", "session/close"]
    );
    assert_eq!(fake.received()[2]["params"]["sessionId"], "agent-session-1");
}

#[tokio::test]
async fn an_agent_without_close_is_only_asked_to_open_a_session() {
    let fake = FakeAcp::new(json!({
        "models": { "current": "m1", "available": ["m1"] },
    }));

    assert_eq!(list(&fake).await, ["m1"]);
    assert_eq!(fake.methods(), ["initialize", "session/new"]);
}

#[tokio::test]
async fn a_failed_close_still_returns_the_list() {
    let fake = FakeAcp::new(json!({
        "close": true,
        "close_error": true,
        "models": { "current": "m1", "available": ["m1"] },
    }));

    assert_eq!(list(&fake).await, ["m1"]);
    assert_eq!(
        fake.methods(),
        ["initialize", "session/new", "session/close"]
    );
}
