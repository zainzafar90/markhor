use serde_json::{Value, json};
use zenro_contract::adapter::TurnEndStatus;
use zenro_contract::agent_controls::PermissionMode;

use crate::fake_acp::{FakeAcp, ended, run_to_end, start};

fn agent_in(current: &str, available: &[&str]) -> Value {
    json!({
        "modes": { "current": current, "available": available },
        "prompt": [{ "echo": true }],
    })
}

fn index_of(fake: &FakeAcp, method: &str) -> Option<usize> {
    fake.methods().iter().position(|each| each == method)
}

#[tokio::test]
async fn an_agent_starting_in_an_auto_approve_mode_is_moved_to_one_that_asks_before_the_prompt() {
    let fake = FakeAcp::new(agent_in(
        "bypassPermissions",
        &["bypassPermissions", "default"],
    ));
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
async fn a_mode_that_asks_is_left_alone() {
    let fake = FakeAcp::new(agent_in("default", &["default", "bypassPermissions"]));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));

    run_to_end(&mut handle).await;

    assert_eq!(index_of(&fake, "session/set_mode"), None);
}

#[tokio::test]
async fn an_agent_with_only_modes_that_may_not_ask_never_gets_the_prompt() {
    let fake = FakeAcp::new(agent_in("yolo", &["yolo", "build"]));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;
    let (status, error) = ended(&events);

    assert_eq!(status, TurnEndStatus::Failed);
    assert!(error.unwrap().contains("Full access"));
    assert_eq!(index_of(&fake, "session/prompt"), None);
    assert_eq!(index_of(&fake, "session/set_mode"), None);
}

#[tokio::test]
async fn full_access_runs_the_agent_in_whatever_mode_it_starts_in() {
    let fake = FakeAcp::new(agent_in("yolo", &["yolo"]));
    let mut request = fake.request("hi");

    request.controls.permission_mode = PermissionMode::FullAccess;

    let (_adapter, mut handle) = start(&fake, request);
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
    assert_eq!(index_of(&fake, "session/set_mode"), None);
}

#[tokio::test]
async fn a_mode_change_the_agent_refuses_stops_the_turn_before_the_prompt() {
    let mut scenario = agent_in("bypassPermissions", &["bypassPermissions", "default"]);

    scenario["set_mode_error"] = json!(true);

    let fake = FakeAcp::new(scenario);
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert_eq!(ended(&events).0, TurnEndStatus::Failed);
    assert_eq!(index_of(&fake, "session/prompt"), None);
}
