use serde_json::json;

use crate::acp_call::await_response;
use crate::acp_io::Conn;
use crate::acp_session::{Opened, describe};
use crate::acp_timeouts::Timeouts;

#[derive(Debug, PartialEq, Eq)]
pub enum ModelPlan {
    Keep,
    Switch,
    /* never run on a model the person did not pick */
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
            let params = json!({ "sessionId": opened.session_id, "modelId": wanted });
            let id = conn.request("session/set_model", &params);

            await_response(conn, id, timeouts.set_model, |_, _| {})
                .await
                .map(|_| ())
                .map_err(|error| describe("session/set_model", &error))
        }
    }
}

#[cfg(test)]
#[path = "acp-model-tests.rs"]
mod tests;
