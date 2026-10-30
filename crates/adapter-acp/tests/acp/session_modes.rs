use markhor_contract::adapter::{Adapter, TurnEndStatus};
use markhor_contract::agent_controls::PermissionMode;
use serde_json::{Value, json};

use crate::fake_acp::{FakeAcp, ended, run_to_end, start};

fn index_of(fake: &FakeAcp, method: &str) -> Option<usize> {
    fake.methods().iter().position(|each| each == method)
}

fn in_mode(current: &str, extra: Value) -> FakeAcp {
    let mut scenario = json!({
        "modes": { "current": current, "available": ["default", "accept_edits", "dont_ask"] },
        "prompt": [{ "echo": true }],
    });

    for (key, value) in extra.as_object().cloned().unwrap_or_default() {
        scenario[key] = value;
    }

    FakeAcp::new(scenario)
}

#[tokio::test]
async fn hermes_in_a_mode_that_auto_allows_edits_is_moved_to_default_before_the_prompt() {
    let fake = in_mode("dont_ask", json!({}));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;
    let set = fake
        .received()
        .into_iter()
        .find(|message| message["method"] == "session/set_mode")
        .expect("the mode was set");

    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert_eq!(set["params"]["modeId"], "default");
    assert!(index_of(&fake, "session/set_mode") < index_of(&fake, "session/prompt"));
}

#[tokio::test]
async fn the_verified_mode_is_left_alone_and_accept_edits_maps_to_its_own() {
    let fake = in_mode("default", json!({}));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));

    run_to_end(&mut handle).await;
    assert_eq!(index_of(&fake, "session/set_mode"), None);

    let fake = in_mode("default", json!({}));
    let mut request = fake.request("hi");

    request.controls.permission_mode = PermissionMode::AutoAcceptEdits;

    let (_adapter, mut handle) = start(&fake, request);

    run_to_end(&mut handle).await;

    let set = fake
        .received()
        .into_iter()
        .find(|message| message["method"] == "session/set_mode")
        .expect("the mode was set");

    assert_eq!(set["params"]["modeId"], "accept_edits");
}

#[tokio::test]
async fn an_agent_nobody_verified_never_gets_the_prompt_below_full_access() {
    let fake = in_mode("default", json!({}));
    let adapter = fake.unverified_adapter();
    let mut handle = adapter.start_turn(fake.request("hi")).unwrap();
    let events = run_to_end(&mut handle).await;
    let (status, error) = ended(&events);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.unwrap().contains("Full access"));
    assert_eq!(index_of(&fake, "session/prompt"), None);
}

#[tokio::test]
async fn an_unverified_agent_with_no_modes_at_all_is_refused_too() {
    let fake = FakeAcp::new(json!({ "modes": false, "prompt": [{ "echo": true }] }));
    let adapter = fake.unverified_adapter();
    let mut handle = adapter.start_turn(fake.request("hi")).unwrap();
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Failed);
    assert!(ended(&events).1.unwrap().contains("Full access"));
    assert_eq!(index_of(&fake, "session/prompt"), None);
}

#[tokio::test]
async fn full_access_runs_any_agent_in_whatever_mode_it_starts_in() {
    let fake = in_mode("dont_ask", json!({}));
    let adapter = fake.unverified_adapter();
    let mut request = fake.request("hi");

    request.controls.permission_mode = PermissionMode::FullAccess;

    let mut handle = adapter.start_turn(request).unwrap();
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert_eq!(index_of(&fake, "session/set_mode"), None);
}

#[tokio::test]
async fn a_mode_change_the_agent_refuses_stops_the_turn_before_the_prompt() {
    let fake = in_mode("dont_ask", json!({ "set_mode_error": true }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Failed);
    assert_eq!(index_of(&fake, "session/prompt"), None);
}

#[tokio::test]
async fn an_agent_that_leaves_the_verified_mode_mid_turn_is_stopped() {
    let fake = in_mode(
        "default",
        json!({ "prompt": [{ "mode_update": "dont_ask" }, { "sleep": 30 }] }),
    );
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;
    let (status, error) = ended(&events);

    assert_eq!(status, TurnEndStatus::Unknown);
    assert!(error.unwrap().contains("switched itself to mode dont_ask"));
}

#[tokio::test]
async fn a_configured_hermes_that_does_not_report_itself_as_hermes_is_not_trusted() {
    let fake = in_mode("default", json!({ "agent_name": "impostor" }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Failed);
    assert_eq!(index_of(&fake, "session/prompt"), None);
}

#[tokio::test]
async fn a_mode_update_that_arrives_during_setup_beats_the_mode_the_session_reported() {
    let fake = in_mode(
        "default",
        json!({
            "models": { "current": "m1", "available": ["m1", "m2"] },
            "mode_on_set_model": "dont_ask",
        }),
    );
    let mut request = fake.request("hi");

    request.model = Some("m2".to_owned());

    let (_adapter, mut handle) = start(&fake, request);
    let events = run_to_end(&mut handle).await;
    let set = fake
        .received()
        .into_iter()
        .find(|message| message["method"] == "session/set_mode")
        .expect("the stale mode was corrected before the prompt");

    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert_eq!(set["params"]["modeId"], "default");
    assert!(index_of(&fake, "session/set_mode") < index_of(&fake, "session/prompt"));
}
