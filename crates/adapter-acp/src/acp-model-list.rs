use std::path::Path;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::model_list::{ModelInfo, ModelSource, ProbedModels};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::oneshot;

use crate::acp_call::await_response;
use crate::acp_init::{initialize_params, parse_init};
use crate::acp_io::Conn;
use crate::acp_launch::spawn_agent;
use crate::acp_session::describe;
use crate::acp_spec::AcpAgentSpec;
use crate::acp_timeouts::Timeouts;

/* the agent's current model is what Default runs */
pub fn listed_models(response: &Value) -> Vec<ModelInfo> {
    let models = response.get("models");
    let current = models
        .and_then(|models| models.get("currentModelId"))
        .and_then(Value::as_str);
    let offered = models
        .and_then(|models| models.get("availableModels"))
        .and_then(Value::as_array)
        .into_iter()
        .flatten();

    offered
        .filter_map(|model| {
            let id = model.get("modelId").and_then(Value::as_str)?;
            let label = model.get("name").and_then(Value::as_str).unwrap_or(id);

            Some(ModelInfo {
                id: id.to_owned(),
                label: label.to_owned(),
                is_default: current == Some(id),
                efforts: None,
                context_window: None,
                accepts_images: None,
            })
        })
        .collect()
}

pub fn probe_models(
    spec: AcpAgentSpec,
    cwd: &Path,
    timeouts: Timeouts,
) -> ProbeReply<ProbedModels> {
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let cwd = cwd.to_string_lossy().into_owned();

    runtime.spawn(async move {
        if reply.send(ask(&spec, &cwd, timeouts).await).is_err() {
            tracing::debug!("acp model list answered after its caller left");
        }
    });

    receiver
}

async fn ask(
    spec: &AcpAgentSpec,
    cwd: &str,
    timeouts: Timeouts,
) -> Result<ProbedModels, ProbeError> {
    let (mut group, pipes) =
        spawn_agent(spec, cwd, None).map_err(|error| ProbeError::Unavailable(error.to_string()))?;
    let mut conn = Conn::attach(pipes.stdin, pipes.stdout);
    let answer = list_models(&mut conn, cwd, timeouts).await;

    drop(conn);
    group
        .stop(std::time::Duration::ZERO, timeouts.kill_grace)
        .await;

    answer
        .map_err(ProbeError::Failed)
        .map(|models| ProbedModels {
            source: ModelSource::Agent,
            models,
        })
}

/* only opens a session; never prompts */
async fn list_models(
    conn: &mut Conn,
    cwd: &str,
    timeouts: Timeouts,
) -> Result<Vec<ModelInfo>, String> {
    let id = conn.request("initialize", &initialize_params());
    let init = await_response(conn, id, timeouts.initialize, |_, _| {})
        .await
        .map_err(|error| describe("initialize", &error))?;

    let caps = parse_init(&init)?;

    let id = conn.request("session/new", &json!({ "cwd": cwd, "mcpServers": [] }));
    let session = await_response(conn, id, timeouts.session_new, |_, _| {})
        .await
        .map_err(|error| describe("session/new", &error))?;

    if caps.close {
        close_listing_session(conn, &session, timeouts).await;
    }

    Ok(listed_models(&session))
}

/* a failed close never drops the list */
async fn close_listing_session(conn: &mut Conn, session: &Value, timeouts: Timeouts) {
    let Some(id) = session.get("sessionId").and_then(Value::as_str) else {
        return;
    };
    let call = conn.request("session/close", &json!({ "sessionId": id }));

    if let Err(error) = await_response(conn, call, timeouts.cancel_grace, |_, _| {}).await {
        tracing::debug!(error = %describe("session/close", &error), "list session left open");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_and_the_current_model_come_from_the_session_reply() {
        let reply = json!({ "models": {
            "currentModelId": "fast",
            "availableModels": [
                { "modelId": "fast", "name": "Fast" },
                { "modelId": "deep" },
            ],
        }});
        let models = listed_models(&reply);

        assert_eq!(models[0].label, "Fast");
        assert!(models[0].is_default);
        assert_eq!(models[1].label, "deep");
        assert!(!models[1].is_default);
    }

    #[test]
    fn a_reply_with_no_models_lists_none() {
        assert!(listed_models(&json!({ "sessionId": "s" })).is_empty());
    }
}
