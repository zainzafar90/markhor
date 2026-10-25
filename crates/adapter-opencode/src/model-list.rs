use std::time::Duration;

use serde_json::Value;
use zenro_contract::model_list::ModelInfo;

use crate::api::success_json;
use crate::http::Endpoint;

pub const PROBE_LIMIT: Duration = Duration::from_secs(5);

/* GET /api/model and /api/model/default; read-only */
pub async fn list_models(endpoint: &Endpoint, limit: Duration) -> Result<Vec<ModelInfo>, String> {
    let read = async |path: &str| {
        let reply = endpoint
            .call("GET", path, None, None, limit)
            .await
            .map_err(|error| format!("could not list OpenCode models: {error}"))?;

        success_json(&reply, "model list")
    };
    let all = read("/api/model").await?;
    let default = read("/api/model/default").await?;

    parse_models(&all, &default)
}

/* ids are provider/model, as turns take them */
pub fn parse_models(all: &Value, default: &Value) -> Result<Vec<ModelInfo>, String> {
    let items = all
        .get("data")
        .unwrap_or(all)
        .as_array()
        .ok_or("OpenCode model list is not an array")?;
    let default = model_id(default.get("data").unwrap_or(default));

    Ok(items
        .iter()
        .filter(|item| item.get("enabled").and_then(Value::as_bool) != Some(false))
        .filter_map(|item| {
            let id = model_id(item)?;

            Some(ModelInfo {
                label: item
                    .get("name")
                    .and_then(Value::as_str)
                    .unwrap_or(&id)
                    .to_owned(),
                is_default: default.as_deref() == Some(id.as_str()),
                efforts: efforts(item),
                id,
            })
        })
        .collect())
}

/* variants that set reasoningEffort; none: unknown */
fn efforts(item: &Value) -> Option<Vec<String>> {
    let levels: Vec<String> = item
        .get("variants")?
        .as_array()?
        .iter()
        .filter_map(|variant| variant.pointer("/settings/reasoningEffort")?.as_str())
        .map(str::to_owned)
        .collect();

    (!levels.is_empty()).then_some(levels)
}

fn model_id(item: &Value) -> Option<String> {
    let provider = item.get("providerID").and_then(Value::as_str)?;
    let id = item.get("id").and_then(Value::as_str)?;

    Some(format!("{provider}/{id}"))
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn enabled_models_list_with_the_default_marked() {
        let all = json!({ "data": [
            { "id": "claude-sonnet-5", "modelID": "claude-sonnet-5", "providerID": "anthropic",
              "name": "Claude Sonnet 5", "enabled": true,
              "variants": [{ "id": "high", "settings": { "reasoningEffort": "high" } }, { "id": "x" }] },
            { "id": "gpt-5.5", "providerID": "openai", "name": "GPT-5.5", "enabled": false },
            { "id": "kimi-k3", "providerID": "openrouter", "enabled": true },
        ] });
        let default = json!({ "data": { "id": "claude-sonnet-5", "providerID": "anthropic" } });
        let models = parse_models(&all, &default).unwrap();
        let rows: Vec<(&str, &str, bool)> = models
            .iter()
            .map(|m| (m.id.as_str(), m.label.as_str(), m.is_default))
            .collect();

        assert_eq!(
            rows,
            [
                ("anthropic/claude-sonnet-5", "Claude Sonnet 5", true),
                ("openrouter/kimi-k3", "openrouter/kimi-k3", false),
            ]
        );
        assert_eq!(models[0].efforts, Some(vec!["high".to_owned()]));
        assert_eq!(models[1].efforts, None);
        assert!(parse_models(&json!({ "data": {} }), &json!(null)).is_err());
        assert!(
            parse_models(&json!([]), &json!({ "data": null }))
                .unwrap()
                .is_empty()
        );
    }
}
