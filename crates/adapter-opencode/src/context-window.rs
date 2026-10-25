use std::time::Duration;

use serde_json::Value;
use zenro_contract::adapter::AdapterEvent;
use zenro_contract::context_window::{Compaction, ContextFill};

use crate::api::success_json;
use crate::http::Endpoint;
use crate::model_list::model_id;
use crate::payload::Tokens;

/* a step's whole prompt plus its reply */
pub fn step_fill(tokens: &Tokens) -> u64 {
    let (read, write) = tokens.cache.unwrap_or((0, 0));

    tokens.input + read + write + tokens.output + tokens.reasoning
}

/* the summary call read the old context */
pub fn compacted(tokens: Option<&Tokens>) -> AdapterEvent {
    let before_tokens = tokens.map(|tokens| {
        let (read, write) = tokens.cache.unwrap_or((0, 0));

        tokens.input + read + write
    });

    AdapterEvent::Compacted(Compaction {
        before_tokens,
        after_tokens: None,
    })
}

/* Model.Info.limit: input when set, else context */
pub fn window_of(all: &Value, model: &str) -> Option<u64> {
    let items = all.get("data").unwrap_or(all).as_array()?;
    let item = items
        .iter()
        .find(|item| model_id(item).as_deref() == Some(model))?;
    let limit = item.get("limit")?;

    limit
        .get("input")
        .and_then(Value::as_u64)
        .or_else(|| limit.get("context").and_then(Value::as_u64))
        .filter(|window| *window > 0)
}

/* a failed lookup leaves the window unknown */
pub async fn context_window(endpoint: &Endpoint, model: &str, limit: Duration) -> Option<u64> {
    let read = match endpoint.call("GET", "/api/model", None, None, limit).await {
        Ok(reply) => success_json(&reply, "model list"),
        Err(error) => Err(error.to_string()),
    };

    match read {
        Ok(all) => window_of(&all, model),
        Err(error) => {
            tracing::debug!(%error, "opencode context window unknown");

            None
        }
    }
}

pub fn fill_event(used_tokens: u64, window_tokens: Option<u64>) -> AdapterEvent {
    AdapterEvent::Context(ContextFill {
        used_tokens,
        window_tokens,
    })
}

#[cfg(test)]
#[path = "context-window-tests.rs"]
mod tests;
