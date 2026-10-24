//! Request handlers. Store work runs on the blocking pool so a client
//! disconnect cannot cancel a transaction midway; the commit either happens
//! or not, and a same-ID retry resolves which.

use axum::Json;
use axum::body::Bytes;
use axum::extract::{Extension, Path, State};
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{IntoResponse, Response};

use super::{AppState, Principal, error_body};
use crate::model::IntakeError;
use crate::submit::Submission;

pub async fn submit(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path(conversation_id): Path<String>,
    headers: HeaderMap,
    body: Bytes,
) -> Response {
    let is_json = headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| {
            v.split(';')
                .next()
                .is_some_and(|m| m.trim() == "application/json")
        });
    if !is_json {
        return error_body(
            StatusCode::UNSUPPORTED_MEDIA_TYPE,
            "unsupported_media_type",
            "application/json required",
        )
        .into_response();
    }
    let submission: Submission = match serde_json::from_slice(&body) {
        Ok(s) => s,
        Err(e) => {
            return error_body(StatusCode::BAD_REQUEST, "invalid_request", &e.to_string())
                .into_response();
        }
    };
    // A submitted device_id is a claim, never an authorization input.
    if submission
        .device_id
        .as_ref()
        .is_some_and(|d| *d != principal.0)
    {
        return error_body(
            StatusCode::FORBIDDEN,
            "device_mismatch",
            "device_id differs from authenticated device",
        )
        .into_response();
    }
    let store = state.store.clone();
    let result = tokio::task::spawn_blocking(move || {
        store.accept(&conversation_id, &principal.0, &submission)
    })
    .await;
    match result {
        Ok(Ok(accepted)) => {
            let status = if accepted.replayed {
                StatusCode::OK
            } else {
                StatusCode::CREATED
            };
            (status, Json(accepted)).into_response()
        }
        Ok(Err(e)) => intake_error(e),
        Err(_) => intake_error(IntakeError::Persistence("intake task failed".into())),
    }
}

pub async fn command(
    State(state): State<AppState>,
    Extension(_principal): Extension<Principal>,
    Path(command_id): Path<String>,
) -> Response {
    let store = state.store.clone();
    match tokio::task::spawn_blocking(move || store.command(&command_id)).await {
        Ok(Ok(accepted)) => Json(accepted).into_response(),
        Ok(Err(e)) => intake_error(e),
        Err(_) => intake_error(IntakeError::Persistence("read task failed".into())),
    }
}

/// Read identity of this environment, for clients to bind submissions to.
pub async fn environment(
    State(state): State<AppState>,
    Extension(_principal): Extension<Principal>,
) -> Response {
    let store = state.store.clone();
    match tokio::task::spawn_blocking(move || store.environment()).await {
        Ok(Ok(info)) => Json(info).into_response(),
        Ok(Err(e)) => intake_error(e),
        Err(_) => intake_error(IntakeError::Persistence("read task failed".into())),
    }
}

/// Unknown API path (reached only after authentication).
pub async fn not_found() -> Response {
    error_body(StatusCode::NOT_FOUND, "not_found", "no such API route").into_response()
}

pub async fn queue(
    State(state): State<AppState>,
    Extension(_principal): Extension<Principal>,
    Path(conversation_id): Path<String>,
) -> Response {
    let store = state.store.clone();
    match tokio::task::spawn_blocking(move || store.queue_view(&conversation_id)).await {
        Ok(Ok(view)) => Json(view).into_response(),
        Ok(Err(e)) => intake_error(e),
        Err(_) => intake_error(IntakeError::Persistence("read task failed".into())),
    }
}

fn intake_error(error: IntakeError) -> Response {
    let (status, code, message) = match &error {
        IntakeError::Invalid(m) => (StatusCode::BAD_REQUEST, "invalid_request", m.clone()),
        IntakeError::Unsupported(m) => (
            StatusCode::UNPROCESSABLE_ENTITY,
            "unsupported_command",
            m.clone(),
        ),
        IntakeError::UnknownConversation => {
            (StatusCode::NOT_FOUND, "unknown_conversation", String::new())
        }
        IntakeError::UnknownCommand => (StatusCode::NOT_FOUND, "unknown_command", String::new()),
        IntakeError::EnvironmentMismatch { actual } => (
            StatusCode::CONFLICT,
            "environment_mismatch",
            format!("this server is environment {actual}; nothing was stored"),
        ),
        IntakeError::IdConflict => (
            StatusCode::CONFLICT,
            "command_id_conflict",
            "command_id is bound to a different submitted intent; original preserved".into(),
        ),
        IntakeError::RevisionConflict { current } => (
            StatusCode::CONFLICT,
            "revision_conflict",
            format!("current revision {current}"),
        ),
        IntakeError::ResyncRequired { current } => (
            StatusCode::CONFLICT,
            "resync_required",
            format!("server revision is {current}"),
        ),
        IntakeError::Persistence(detail) => {
            // Internal detail stays in the server log, not the response.
            eprintln!("zenro-intake: persistence failure: {detail}");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "persistence_failed",
                "not acknowledged; resubmit with the same command_id".into(),
            )
        }
    };
    error_body(status, code, &message).into_response()
}
