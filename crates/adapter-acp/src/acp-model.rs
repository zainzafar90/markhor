use serde_json::json;

use crate::acp_call::await_response;
use crate::acp_io::Conn;
use crate::acp_session::{Opened, describe};
use crate::acp_timeouts::Timeouts;

#[derive(Debug, PartialEq, Eq)]
pub enum ModelPlan {
    Keep,
    Switch,
    /* refuse rather than run another model */
    Refuse,
}

pub fn model_plan(wanted: Option<&str>, opened: &Opened) -> ModelPlan {
    let Some(wanted) = wanted else {
        return ModelPlan::Keep;
    };

    if opened.current_model.as_deref() == Some(wanted) {
        return ModelPlan::Keep;
    }

    match opened.models.iter().any(|offered| offered == wanted) {
        true => ModelPlan::Switch,
        false => ModelPlan::Refuse,
    }
}

/* option id first, set_model otherwise */
fn switch_call(opened: &Opened, model: &str) -> (&'static str, serde_json::Value) {
    match &opened.model_config_id {
        Some(config) => (
            "session/set_config_option",
            json!({ "sessionId": opened.session_id, "configId": config, "value": model }),
        ),
        None => (
            "session/set_model",
            json!({ "sessionId": opened.session_id, "modelId": model }),
        ),
    }
}

/* later updates beat what the open reported */
pub fn refresh_model(conn: &mut Conn, opened: &mut Opened) {
    conn.drain_notes();

    if let Some(seen) = conn.watch.take_model() {
        opened.current_model = Some(seen);
    }
}

pub async fn apply_model(
    conn: &mut Conn,
    wanted: Option<&str>,
    opened: &Opened,
    timeouts: &Timeouts,
) -> Result<(), String> {
    match model_plan(wanted, opened) {
        ModelPlan::Keep => Ok(()),
        ModelPlan::Refuse => Err(format!(
            "The agent does not offer the model {}.",
            wanted.unwrap_or_default()
        )),
        ModelPlan::Switch => {
            let (method, params) = switch_call(opened, wanted.unwrap_or_default());
            let id = conn.request(method, &params);

            await_response(conn, id, timeouts.set_model, |_, _| {})
                .await
                .map(|_| ())
                .map_err(|error| describe(method, &error))
        }
    }
}

#[cfg(test)]
#[path = "acp-model-tests.rs"]
mod tests;
