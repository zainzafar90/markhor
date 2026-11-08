use serde_json::json;

use super::*;

fn option(options: serde_json::Value) -> serde_json::Value {
    json!({ "configOptions": [
        { "id": "mode", "category": "mode", "type": "select", "currentValue": "a", "options": [] },
        { "id": " model ", "category": "model", "type": "select", "currentValue": "fast",
          "options": options },
    ]})
}

#[test]
fn a_flat_option_gives_ids_names_current_and_its_config_id() {
    let menu = model_menu(&option(json!([
        { "value": "fast", "name": "Fast" },
        { "value": "deep" },
    ])));

    assert_eq!(menu.config_id.as_deref(), Some("model"));
    assert_eq!(menu.current.as_deref(), Some("fast"));
    assert_eq!(
        menu.choices,
        [
            ("fast".to_owned(), "Fast".to_owned()),
            ("deep".to_owned(), "deep".to_owned())
        ]
    );
}

#[test]
fn grouped_options_flatten_and_repeats_drop() {
    let menu = model_menu(&option(json!([
        { "group": "g", "name": "G", "options": [{ "value": "fast" }, { "value": "deep" }] },
        { "value": "deep", "name": "Again" },
    ])));
    let ids: Vec<_> = menu.choices.iter().map(|(id, _)| id.as_str()).collect();

    assert_eq!(ids, ["fast", "deep"]);
}

#[test]
fn the_option_beats_the_models_block_and_oversize_lists_are_cut() {
    let many: Vec<_> = (0..300)
        .map(|n| json!({ "value": format!("m{n}") }))
        .collect();
    let mut reply = option(json!(many));

    reply["models"] = json!({ "currentModelId": "x", "availableModels": [{ "modelId": "x" }] });

    assert_eq!(model_menu(&reply).choices.len(), 256);
    assert_eq!(model_menu(&reply).current.as_deref(), Some("fast"));
}

#[test]
fn without_an_option_the_models_block_is_used_and_has_no_config_id() {
    let menu = model_menu(&json!({ "models": {
        "currentModelId": "a", "availableModels": [{ "modelId": "a", "name": "A" }] } }));

    assert_eq!(menu.config_id, None);
    assert_eq!(menu.choices, [("a".to_owned(), "A".to_owned())]);
    assert!(model_menu(&json!({ "sessionId": "s" })).choices.is_empty());
}
