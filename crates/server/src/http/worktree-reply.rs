use axum::Json;
use axum::http::StatusCode;

use crate::http::error::ApiError;
use crate::http::write_routes::Reply;
use crate::op_error::OpError;
use crate::server_app::App;

/* logs the outcome without its payload */
pub fn reply<T>(app: &App, what: &str, result: Result<T, OpError>) -> Reply<T> {
    let env = app.environment_id();

    match &result {
        Ok(_) => tracing::info!(what, "worktree request done"),
        Err(error) => tracing::info!(what, code = ?error.code(), "worktree request refused"),
    }

    let value = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(value)))
}
