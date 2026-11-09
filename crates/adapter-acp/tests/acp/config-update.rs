use markhor_contract::adapter::{Adapter, AdapterEvent, TurnEndStatus};
use serde_json::json;

use crate::fake_acp::{FakeAcp, ended, run_to_end, start};

fn model_update(current: &str) -> serde_json::Value {
    json!({
        "sessionUpdate": "config_option_update",
        "configOptions": [{
            "id": "model-option", "name": "Model", "category": "model", "type": "select",
            "currentValue": current, "options": [],
        }],
    })
}

#[tokio::test]
async fn a_config_option_update_changes_the_model_the_chat_shows() {
    let fake = FakeAcp::new(json!({
        "load_session": true,
        "model_config": { "id": "model-option", "current": "fast", "available": ["fast", "deep"] },
        "load_replay": [model_update("deep")],
        "prompt": [],
    }));
    let adapter = fake.adapter();
    let mut handle = adapter
        .start_turn(fake.resumed("hi", "agent-session-1"))
        .unwrap();
    let events = run_to_end(&mut handle).await;
    let shown = events.iter().find_map(|event| match event {
        AdapterEvent::SessionStarted { model, .. } => Some(model.as_str()),
        _ => None,
    });

    assert_eq!(shown, Some("deep"));
}

#[tokio::test]
async fn a_config_option_mode_update_during_setup_beats_the_reported_mode() {
    let fake = FakeAcp::new(json!({
        "models": { "current": "m1", "available": ["m1", "m2"] },
        "config_mode_on_set_model": "dont_ask",
        "prompt": [],
    }));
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
}

#[tokio::test]
async fn a_model_the_agent_switches_to_mid_turn_is_reported() {
    let fake = FakeAcp::new(json!({
        "models": { "current": "fast", "available": ["fast", "deep"] },
        "prompt": [{ "update": model_update("deep") }],
    }));
    let (_adapter, mut handle) = start(&fake, fake.request("hi"));
    let events = run_to_end(&mut handle).await;

    assert!(events.contains(&AdapterEvent::ModelChanged("deep".to_owned())));
    assert_eq!(ended(&events).0, TurnEndStatus::Completed);
}
