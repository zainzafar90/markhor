use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply};
use markhor_contract::model_list::{ModelInfo, ModelSource, ProbedModels};
use serde_json::Value;

use crate::command_list::{Answering, control_answer, probe_handshake};
use crate::model_list::{claude_models, variant_rows};

const DEFAULT_ID: &str = "default";
/* under the catalog's five second deadline */
const ANSWER_LIMIT: Duration = Duration::from_millis(4_500);

fn text<'a>(item: &'a Value, key: &str) -> Option<&'a str> {
    item.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|text| !text.is_empty())
}

/* "Sonnet 5.5 · Efficient for routine tasks" */
fn default_name(item: &Value) -> Option<&str> {
    text(item, "description")
        .and_then(|about| about.split_once(" · "))
        .map(|(name, _)| name)
        .or_else(|| text(item, "resolvedModel"))
}

fn efforts(item: &Value) -> Option<Vec<String>> {
    let levels = item.get("supportedEffortLevels")?.as_array()?;

    Some(
        levels
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect(),
    )
}

fn row(item: &Value) -> Option<ModelInfo> {
    let id = text(item, "value")?;
    let is_default = id == DEFAULT_ID;
    let label = match default_name(item).filter(|_| is_default) {
        Some(name) => format!("Default ({name})"),
        None => text(item, "displayName").unwrap_or(id).to_owned(),
    };

    Some(ModelInfo {
        id: id.to_owned(),
        label,
        is_default,
        efforts: efforts(item),
        context_window: None,
        /* the handshake sends no flag; the default may be a pin */
        accepts_images: (!is_default).then_some(true),
    })
}

fn listed(found: &Value) -> Result<Vec<ModelInfo>, String> {
    let mut models: Vec<ModelInfo> = found
        .get("models")
        .and_then(Value::as_array)
        .map(|items| items.iter().filter_map(row).collect())
        .unwrap_or_default();

    if models.is_empty() {
        return Err("claude's handshake lists no models".to_owned());
    }

    for variant in variant_rows() {
        if !models.iter().any(|model| model.id == variant.id) {
            models.push(variant);
        }
    }

    Ok(models)
}

/* None: not our answer yet */
pub fn parse_models(line: &str) -> Option<Result<Vec<ModelInfo>, String>> {
    Some(control_answer(line)?.and_then(|found| listed(&found)))
}

fn parse_probed(line: &str) -> Option<Result<ProbedModels, String>> {
    Some(parse_models(line)?.map(|models| ProbedModels {
        source: ModelSource::Agent,
        models,
    }))
}

/* any failure serves the fixed list */
fn fixed_list(error: ProbeError) -> Result<ProbedModels, ProbeError> {
    tracing::info!(%error, "claude's model list fell back to the fixed one");

    Ok(claude_models(|_| None))
}

fn probe_within(
    configured: &Path,
    cwd: &Path,
    config_root: Option<&Path>,
    limit: Duration,
) -> ProbeReply<ProbedModels> {
    let answer = Answering {
        parse: parse_probed,
        recover: fixed_list,
        limit: Some(limit),
    };

    probe_handshake(configured, cwd, config_root, answer)
}

pub fn probe_handshake_models(
    configured: &Path,
    cwd: &Path,
    config_root: Option<&Path>,
) -> ProbeReply<ProbedModels> {
    probe_within(configured, cwd, config_root, ANSWER_LIMIT)
}

#[cfg(test)]
#[path = "model-handshake-tests.rs"]
mod tests;
