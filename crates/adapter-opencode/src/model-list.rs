use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::model_list::{ModelInfo, ModelSource, ProbedModels};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::oneshot;

use crate::http::Endpoint;
use crate::model_list_cli::probe_cli_models;
use crate::model_list_images::accepts_images;
use crate::server::ServerSlot;
use crate::session_api::success_json;

pub const PROBE_LIMIT: Duration = Duration::from_secs(5);

/* no directory: OpenCode uses its server's folder */
async fn read(
    endpoint: &Endpoint,
    path: &str,
    directory: Option<&str>,
    limit: Duration,
) -> Result<Value, String> {
    let reply = endpoint
        .call("GET", path, directory, None, limit)
        .await
        .map_err(|error| format!("could not list OpenCode models: {error}"))?;

    success_json(&reply, "model list")
}

/* defaults differ per folder: the list marks none */
pub async fn list_models(endpoint: &Endpoint, limit: Duration) -> Result<ProbedModels, ProbeError> {
    let all = read(endpoint, "/api/model", None, limit)
        .await
        .map_err(ProbeError::Failed)?;

    Ok(ProbedModels {
        source: ModelSource::Agent,
        models: parse_models(&all).map_err(ProbeError::Failed)?,
    })
}

/* the chat folder's model, shaped for set_model */
pub async fn default_model(
    endpoint: &Endpoint,
    directory: &str,
    limit: Duration,
) -> Result<Value, String> {
    let reply = read(endpoint, "/api/model/default", Some(directory), limit).await?;

    default_ref(&reply).ok_or_else(|| "OpenCode reports no default model".to_owned())
}

fn default_ref(reply: &Value) -> Option<Value> {
    let data = reply.get("data").unwrap_or(reply);

    model_id(data)?;

    Some(json!({ "providerID": data.get("providerID")?, "id": data.get("id")? }))
}

/* ids are provider/model, as turns take them */
pub fn parse_models(all: &Value) -> Result<Vec<ModelInfo>, String> {
    let items = all
        .get("data")
        .unwrap_or(all)
        .as_array()
        .ok_or("OpenCode model list is not an array")?;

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
                is_default: false,
                efforts: efforts(item),
                context_window: window(item),
                accepts_images: accepts_images(item),
                id,
            })
        })
        .collect())
}

/* input cap, else the whole window */
fn window(item: &Value) -> Option<u64> {
    let limit = item.get("limit")?;
    let size = |key: &str| limit.get(key).and_then(Value::as_u64);

    size("input")
        .or_else(|| size("context"))
        .filter(|tokens| *tokens > 0)
}

/* turns send the variant id back */
fn efforts(item: &Value) -> Option<Vec<String>> {
    let levels: Vec<String> = item
        .get("variants")?
        .as_array()?
        .iter()
        .filter_map(|variant| variant.get("id")?.as_str())
        .map(str::to_owned)
        .collect();

    (!levels.is_empty()).then_some(levels)
}

pub(crate) fn model_id(item: &Value) -> Option<String> {
    let provider = item.get("providerID").and_then(Value::as_str)?;
    let id = item.get("id").and_then(Value::as_str)?;

    Some(format!("{provider}/{id}"))
}

/* never starts a server; idle uses the CLI */
pub fn probe_models(
    server: &ServerSlot,
    binary: &Path,
    cwd: &Path,
    request_limit: Duration,
) -> ProbeReply<ProbedModels> {
    let Some(live) = server.running() else {
        return probe_cli_models(binary, cwd, request_limit);
    };
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let limit = request_limit.min(PROBE_LIMIT);

    runtime.spawn(async move {
        let answer = list_models(&live.endpoint, limit).await;

        if reply.send(answer).is_err() {
            tracing::debug!("opencode model list answered after its caller left");
        }
    });

    receiver
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enabled_models_list_with_no_default_since_it_is_per_folder() {
        let all = json!({ "data": [
            { "id": "claude-sonnet-5", "modelID": "claude-sonnet-5", "providerID": "anthropic",
              "name": "Claude Sonnet 5", "enabled": true,
              "limit": { "context": 200000, "output": 64000 },
              "variants": [{ "id": "high", "settings": { "reasoningEffort": "high" } }, { "id": "x" }] },
            { "id": "gpt-5.5", "providerID": "openai", "name": "GPT-5.5", "enabled": false },
            { "id": "kimi-k3", "providerID": "openrouter", "enabled": true, "limit": { "input": 272000, "context": 400000 } },
        ] });
        let models = parse_models(&all).unwrap();
        let rows: Vec<(&str, &str, bool)> = models
            .iter()
            .map(|m| (m.id.as_str(), m.label.as_str(), m.is_default))
            .collect();

        assert_eq!(
            rows,
            [
                ("anthropic/claude-sonnet-5", "Claude Sonnet 5", false),
                ("openrouter/kimi-k3", "openrouter/kimi-k3", false),
            ]
        );
        assert_eq!(
            models[0].efforts,
            Some(vec!["high".to_owned(), "x".to_owned()])
        );
        assert_eq!(models[1].efforts, None);
        assert_eq!(models[0].context_window, Some(200_000));
        assert_eq!(models[1].context_window, Some(272_000));
        assert!(parse_models(&json!({ "data": {} })).is_err());
        assert!(parse_models(&json!([])).unwrap().is_empty());
    }

    #[test]
    fn the_default_keeps_only_what_set_model_takes() {
        let reply = json!({ "data": { "id": "big", "providerID": "opencode", "name": "Big" } });

        assert_eq!(
            default_ref(&reply),
            Some(json!({ "providerID": "opencode", "id": "big" }))
        );
        assert_eq!(default_ref(&json!({ "data": null })), None);
    }
}
