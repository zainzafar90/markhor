use serde_json::{Value, json};

use crate::wire::{request_line, text_at};

pub const CONFIG_READ_ID: u64 = 5;
pub const MODEL_LIST_ID: u64 = 6;

/* ponytail: 20 pages caps a runaway cursor */
pub const MAX_LIST_PAGES: usize = 20;

/* what a reset to Default asks next */
#[derive(Debug, PartialEq)]
pub enum ResetStep {
    Use(String),
    NextPage(String),
    NoDefault,
}

/* effective config as seen from the chat's folder */
pub fn config_read_line(cwd: &str) -> String {
    request_line(
        CONFIG_READ_ID,
        "config/read",
        json!({ "cwd": cwd, "includeLayers": false }),
    )
}

pub fn model_list_line(cursor: Option<&str>) -> String {
    request_line(MODEL_LIST_ID, "model/list", json!({ "cursor": cursor }))
}

/* null: config.toml names no model */
pub fn configured_model(result: &Value) -> Option<String> {
    let model = text_at(result, "/config/model");

    (!model.is_empty()).then(|| model.to_owned())
}

pub fn configured_effort(result: &Value) -> Option<String> {
    let effort = text_at(result, "/config/model_reasoning_effort");

    (!effort.is_empty()).then(|| effort.to_owned())
}

pub fn listed_default(page: &Value) -> ResetStep {
    listed(
        page,
        |item| item.get("isDefault").and_then(Value::as_bool) == Some(true),
        "/model",
    )
}

pub fn listed_effort(page: &Value, model: &str) -> ResetStep {
    listed(
        page,
        |item| text_at(item, "/model") == model,
        "/defaultReasoningEffort",
    )
}

fn listed(page: &Value, wanted: impl Fn(&Value) -> bool, field: &str) -> ResetStep {
    let found = page
        .get("data")
        .and_then(Value::as_array)
        .and_then(|items| items.iter().find(|item| wanted(item)))
        .map(|item| text_at(item, field))
        .filter(|value| !value.is_empty());

    if let Some(model) = found {
        return ResetStep::Use(model.to_owned());
    }

    match page.get("nextCursor").and_then(Value::as_str) {
        Some(cursor) => ResetStep::NextPage(cursor.to_owned()),
        None => ResetStep::NoDefault,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_configured_model_wins_and_null_means_none() {
        let set = json!({ "config": { "model": "gpt-5.5" }, "origins": {} });
        let unset = json!({ "config": { "model": null }, "origins": {} });

        assert_eq!(configured_model(&set), Some("gpt-5.5".to_owned()));
        assert_eq!(configured_model(&unset), None);
    }

    #[test]
    fn the_listed_default_is_found_or_paged_or_missing() {
        let page = json!({ "data": [
            { "model": "gpt-5.5", "isDefault": false },
            { "model": "gpt-5.5-codex", "isDefault": true },
        ], "nextCursor": null });
        let partial =
            json!({ "data": [{ "model": "gpt-5.5", "isDefault": false }], "nextCursor": "c2" });
        let empty = json!({ "data": [], "nextCursor": null });

        assert_eq!(
            listed_default(&page),
            ResetStep::Use("gpt-5.5-codex".into())
        );
        assert_eq!(listed_default(&partial), ResetStep::NextPage("c2".into()));
        assert_eq!(listed_default(&empty), ResetStep::NoDefault);
    }
}
