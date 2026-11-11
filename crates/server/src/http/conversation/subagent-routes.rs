use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::reply::ErrorCode;
use serde_json::{Value, json};

use crate::dispatch::active_runs::StopTaskError;
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::server_app::App;
use markhor_contract::ids::RunId;

const MAX_TASK_ID: usize = 128;

pub fn valid_task_id(task_id: &str) -> bool {
    !task_id.is_empty()
        && task_id.len() <= MAX_TASK_ID
        && task_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

fn refusal(error: &StopTaskError) -> (ErrorCode, &'static str) {
    match error {
        StopTaskError::NoRun => (ErrorCode::NotFound, "that agent run is not active"),
        StopTaskError::Unsupported => (
            ErrorCode::Unsupported,
            "this agent cannot stop one sub-agent on its own",
        ),
        StopTaskError::Busy => (
            ErrorCode::RateLimited,
            "the agent is not taking stops right now; try again",
        ),
    }
}

/* the sub-agent ends on its own report */
pub async fn post_subagent_stop(
    State(app): State<Arc<App>>,
    Path((run, task_id)): Path<(String, String)>,
) -> Result<(StatusCode, Json<Value>), ApiError> {
    let env = app.environment_id();
    let run_id = RunId(parse_id(env, &run)?);

    if !valid_task_id(&task_id) {
        return Err(ApiError::invalid(env, "sub-agent id is not valid"));
    }

    if let Err(error) = app.submit.active_runs.stop_task(run_id, task_id) {
        let (code, message) = refusal(&error);

        tracing::info!(%run_id, ?error, "sub-agent stop refused");

        return Err(ApiError::new(Some(env), code, message));
    }

    Ok((StatusCode::ACCEPTED, Json(json!({}))))
}

#[cfg(test)]
mod tests {
    use super::valid_task_id;

    #[test]
    fn only_plain_bounded_ids_pass() {
        assert!(valid_task_id("a1b2-c_3"));
        assert!(!valid_task_id(""));
        assert!(!valid_task_id("a/b"));
        assert!(!valid_task_id(&"a".repeat(129)));
    }
}
