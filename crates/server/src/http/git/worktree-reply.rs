use axum::Json;
use axum::http::StatusCode;
use markhor_contract::reply::ErrorCode;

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

pub fn move_reply<T>(app: &App, what: &str, result: Result<T, OpError>) -> Reply<T> {
    reply(app, what, result).map_err(move_error)
}

fn move_error(error: ApiError) -> ApiError {
    if error.code == ErrorCode::PersistenceFailed {
        return error.with_status(StatusCode::INTERNAL_SERVER_ERROR);
    }

    error
}

#[cfg(test)]
mod tests {
    use axum::response::IntoResponse;

    use super::*;

    #[test]
    fn move_persistence_failure_keeps_its_code_and_returns_500() {
        let error = move_error(ApiError::new(None, ErrorCode::PersistenceFailed, "unknown"));

        assert_eq!(error.code, ErrorCode::PersistenceFailed);
        assert_eq!(
            error.into_response().status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn other_writes_keep_the_documented_persistence_status() {
        let error = ApiError::new(None, ErrorCode::PersistenceFailed, "unknown");

        assert_eq!(
            error.into_response().status(),
            StatusCode::SERVICE_UNAVAILABLE
        );
    }

    #[test]
    fn rejected_moves_keep_their_documented_statuses() {
        for code in [ErrorCode::Invalid, ErrorCode::GitBusy, ErrorCode::GitFailed] {
            let error = move_error(ApiError::new(None, code, "refused"));

            assert_eq!(error.code, code);
            assert_eq!(error.into_response().status().as_u16(), code.http_status());
        }
    }
}
