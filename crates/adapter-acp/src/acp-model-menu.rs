/* ported from T3 Code (MIT): packages/provider-acp-registry/src/server/probe.ts */
use serde_json::Value;

const MAX_MODELS: usize = 256;
const MAX_ID_LENGTH: usize = 128;

pub struct ModelMenu {
    pub current: Option<String>,
    /* id and display name */
    pub choices: Vec<(String, String)>,
    /* the config option that switches the model */
    pub config_id: Option<String>,
}

fn text<'a>(value: &'a Value, key: &str) -> Option<&'a str> {
    value.get(key).and_then(Value::as_str)
}

/* first model select option wins */
fn model_option(response: &Value) -> Option<&Value> {
    response
        .get("configOptions")?
        .as_array()?
        .iter()
        .find(|option| {
            text(option, "category") == Some("model")
                && text(option, "type") == Some("select")
                && text(option, "id").is_some_and(|id| !id.trim().is_empty())
        })
}

/* options are flat or grouped */
fn option_choices(option: &Value) -> Vec<(String, String)> {
    let entries = option
        .get("options")
        .and_then(Value::as_array)
        .into_iter()
        .flatten();

    entries
        .flat_map(
            |entry| match entry.get("options").and_then(Value::as_array) {
                Some(group) => group.iter().collect(),
                None => vec![entry],
            },
        )
        .filter_map(|entry| {
            let id = text(entry, "value")?;

            Some((id.to_owned(), text(entry, "name").unwrap_or(id).to_owned()))
        })
        .collect()
}

fn state_choices(models: &Value) -> Vec<(String, String)> {
    models
        .get("availableModels")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(|model| {
            let id = text(model, "modelId")?;

            Some((id.to_owned(), text(model, "name").unwrap_or(id).to_owned()))
        })
        .collect()
}

fn bounded(choices: Vec<(String, String)>) -> Vec<(String, String)> {
    let mut seen = std::collections::HashSet::new();

    choices
        .into_iter()
        .filter(|(id, _)| !id.is_empty() && id.len() <= MAX_ID_LENGTH)
        .filter(|(id, _)| seen.insert(id.clone()))
        .take(MAX_MODELS)
        .collect()
}

/* option beats the models block */
pub fn model_menu(response: &Value) -> ModelMenu {
    if let Some(option) = model_option(response) {
        return ModelMenu {
            current: text(option, "currentValue").map(str::to_owned),
            choices: bounded(option_choices(option)),
            config_id: text(option, "id").map(|id| id.trim().to_owned()),
        };
    }

    let models = response.get("models").unwrap_or(&Value::Null);

    ModelMenu {
        current: text(models, "currentModelId").map(str::to_owned),
        choices: bounded(state_choices(models)),
        config_id: None,
    }
}

#[cfg(test)]
#[path = "acp-model-menu-tests.rs"]
mod tests;
