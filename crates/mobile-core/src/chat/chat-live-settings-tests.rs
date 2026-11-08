use markhor_contract::harness::Harness;
use markhor_contract::model_list::{AgentModels, ModelInfo};

use super::*;

fn info(id: &str, label: &str, is_default: bool) -> ModelInfo {
    ModelInfo {
        id: id.into(),
        label: label.into(),
        is_default,
        efforts: Some(vec!["low".into(), "medium".into()]),
        context_window: None,
        accepts_images: None,
    }
}

fn reply(models: Vec<ModelInfo>) -> ModelsReply {
    serde_json::from_value(serde_json::json!({
        "environment_id": "01920000-0000-7000-8000-000000000001",
        "agents": [AgentModels { harness: Harness::Claude, source: None, fetched_at: None, models: Some(models), problem: None }],
    }))
    .unwrap()
}

#[test]
fn an_alias_row_never_shows_and_the_real_model_carries_default() {
    let shown = shown(
        AgentKind::Claude,
        &reply(vec![
            info("default", "Default", false),
            info("opus", "Claude Opus 5.5", true),
            info("sonnet", "Claude Sonnet 5.5", false),
        ]),
    );

    assert_eq!(shown.models.len(), 2);
    assert_eq!(
        shown.models.iter().filter(|model| model.is_default).count(),
        1
    );
    assert_eq!(shown.models[0].label, "Claude Opus 5.5");
    assert_eq!(shown.models[0].default_effort.as_deref(), Some("medium"));
}

#[test]
fn an_unresolved_alias_stays_as_one_agent_default_row() {
    let shown = shown(
        AgentKind::Claude,
        &reply(vec![
            info("default", "Default", true),
            info("opus", "Claude Opus 5.5", false),
        ]),
    );

    assert_eq!(shown.models[0].label, "Agent default");
    assert!(shown.models[0].is_default);
    assert_eq!(shown.models.len(), 2);
}

fn claude_reply(label: &str) -> ModelsReply {
    serde_json::from_value(serde_json::json!({
        "environment_id": "01920000-0000-7000-8000-00000000e001",
        "agents": [{
            "harness": "claude", "source": "agent", "fetched_at": null, "problem": null,
            "models": [
                { "id": "default", "label": label, "is_default": true, "efforts": ["low", "high"] },
                { "id": "opus", "label": "Opus 5.5", "is_default": false, "efforts": null }
            ]
        }]
    }))
    .unwrap()
}

#[test]
fn a_named_default_shows_its_model() {
    let shown = shown(AgentKind::Claude, &claude_reply("Default (Sonnet 5.5)"));

    assert_eq!(shown.models[0].id, "default");
    assert_eq!(shown.models[0].label, "Sonnet 5.5");
    assert_eq!(shown.models[0].efforts, vec!["low", "high"]);
}

#[test]
fn a_plain_default_stays_agent_default() {
    let shown = shown(AgentKind::Claude, &claude_reply("Default"));

    assert_eq!(shown.models[0].label, "Agent default");
}

#[test]
fn a_default_that_names_a_listed_model_shows_it_once() {
    let shown = shown(AgentKind::Claude, &claude_reply("Default (Opus 5.5)"));
    let opus: Vec<_> = shown
        .models
        .iter()
        .filter(|model| model.label == "Opus 5.5")
        .collect();

    assert_eq!(opus.len(), 1);
    assert_eq!(opus[0].id, "opus");
    assert!(opus[0].is_default);
    assert_eq!(opus[0].efforts, vec!["low", "high"]);
}
