use markhor_contract::model_list::ModelInfo;
use serde_json::{Value, json};

use crate::app_server_probe::Rpc;

/* ponytail: 20 pages caps a runaway cursor */
const MAX_PAGES: usize = 20;

pub async fn list_models(mut rpc: Rpc) -> Result<Vec<ModelInfo>, String> {
    let mut models: Vec<ModelInfo> = Vec::new();
    let mut cursor: Option<String> = None;

    for _ in 0..MAX_PAGES {
        let page = rpc.call("model/list", json!({ "cursor": cursor })).await?;
        let items = page
            .get("data")
            .and_then(Value::as_array)
            .ok_or("codex model/list reply has no data")?;

        for model in items.iter().filter_map(model_info) {
            if !models.iter().any(|seen| seen.id == model.id) {
                models.push(model);
            }
        }

        cursor = page
            .get("nextCursor")
            .and_then(Value::as_str)
            .map(str::to_owned);

        if cursor.is_none() {
            return Ok(models);
        }
    }

    Err(format!("codex model/list ran past {MAX_PAGES} pages"))
}

/* id is the slug turn/start takes */
fn model_info(item: &Value) -> Option<ModelInfo> {
    if item.get("hidden").and_then(Value::as_bool) == Some(true) {
        return None;
    }

    let id = item.get("model").and_then(Value::as_str)?;
    let efforts = item
        .get("supportedReasoningEfforts")
        .and_then(Value::as_array)
        .map(|all| {
            all.iter()
                .filter_map(|option| option.get("reasoningEffort").and_then(Value::as_str))
                .map(str::to_owned)
                .collect()
        });

    Some(ModelInfo {
        id: id.to_owned(),
        label: item
            .get("displayName")
            .and_then(Value::as_str)
            .unwrap_or(id)
            .to_owned(),
        is_default: item.get("isDefault").and_then(Value::as_bool) == Some(true),
        efforts,
        context_window: None,
        accepts_images: takes_images(item),
    })
}

/* absent list: codex does not say */
fn takes_images(item: &Value) -> Option<bool> {
    let modalities = item.get("inputModalities")?.as_array()?;

    Some(modalities.iter().any(|each| each.as_str() == Some("image")))
}
