use std::sync::Arc;

use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use base64ct::{Base64, Encoding};
use markhor_contract::ids::{EnvironmentId, TerminalId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::terminal::{
    MAX_INPUT_BYTES, ResizeTerminal, TerminalInput, TerminalInputReply,
};
use markhor_contract::write::OkReply;
use serde::Deserialize;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::http::input::{json_body, query_params};
use crate::http::query_number::empty_as_none;
use crate::http::write_routes::parse_id;
use crate::server_app::App;
use crate::terminal::access::device_may_type;
use crate::terminal::open::check_size;
use crate::terminal::session::Session;
use crate::terminal::session_input::InputError;
use crate::terminal::stream::{ended_stream, output_stream};

const NOT_TAKEN: &str = "the shell did not take the input; outcome unknown";

/* the base64 of a full write, with padding */
const MAX_INPUT_TEXT: usize = MAX_INPUT_BYTES.div_ceil(3) * 4;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OutputQuery {
    #[serde(default, deserialize_with = "empty_as_none")]
    after: Option<u64>,
}

pub async fn get_output(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path(id): Path<String>,
    headers: HeaderMap,
    query: Result<Query<OutputQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    let env = app.environment_id();
    let id = TerminalId(parse_id(env, &id)?);
    let query = query_params(env, query)?;

    let after = resume_point(&headers, query.after).map_err(|text| ApiError::invalid(env, text))?;
    let Some(session) = app.terminals.get(id) else {
        let ended = app.terminals.ended(id).and_then(|info| info.ended);

        return ended
            .map(|end| ended_stream(end).into_response())
            .ok_or_else(|| ApiError::new(Some(env), ErrorCode::NotFound, "terminal not found"));
    };

    if after.is_some_and(|at| at > session.shared.end()) {
        return Err(ApiError::invalid(env, "after is ahead of the output"));
    }

    tracing::info!(device = owner.label(), terminal_id = %id, ?after, "terminal attach");

    if after.is_none()
        && let Err(error) = session.nudge_redraw()
    {
        tracing::warn!(terminal_id = %id, %error, "terminal redraw nudge failed");
    }

    let size = session.attach(owner.label());

    Ok(output_stream(session.shared.clone(), after, size, app.shutdown.clone()).into_response())
}

fn resume_point(headers: &HeaderMap, after: Option<u64>) -> Result<Option<u64>, &'static str> {
    match headers.get("last-event-id") {
        Some(value) => value
            .to_str()
            .ok()
            .and_then(|text| text.trim().parse().ok())
            .map(Some)
            .ok_or("Last-Event-ID must be an offset"),
        None => Ok(after),
    }
}

fn live(app: &App, id: &str) -> Result<Arc<Session>, ApiError> {
    let env = app.environment_id();
    let id = TerminalId(parse_id(env, id)?);

    app.terminals
        .get(id)
        .ok_or_else(|| ApiError::new(Some(env), ErrorCode::NotFound, "terminal not found"))
}

pub async fn post_input(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path(id): Path<String>,
    body: Result<Json<TerminalInput>, JsonRejection>,
) -> Result<Json<TerminalInputReply>, ApiError> {
    let env = app.environment_id();
    let body = json_body(env, body)?;

    if body.data.len() > MAX_INPUT_TEXT {
        return Err(ApiError::invalid(env, "one write is at most 64 KiB"));
    }

    let bytes = Base64::decode_vec(&body.data)
        .map_err(|_| ApiError::invalid(env, "data must be base64"))?;
    let session = live(&app, &id)?;
    let outcome = session
        .input(&body.client_id, body.seq, &bytes, || {
            device_may_type(&app.data_dir, &owner)
        })
        .await
        .map_err(|error| input_error(env, error))?;

    Ok(Json(TerminalInputReply {
        environment_id: env,
        applied: outcome.applied,
        next_seq: outcome.next_seq,
    }))
}

fn input_error(env: EnvironmentId, error: InputError) -> ApiError {
    let known = |code, text: &str| ApiError::new(Some(env), code, text);

    match error {
        InputError::BadClient => {
            ApiError::invalid(env, "client_id must be 1 to 64 plain characters")
        }
        InputError::TooLarge => ApiError::invalid(env, "one write is at most 64 KiB"),
        InputError::Changed => {
            ApiError::invalid(env, "this write was partly typed; resend the same bytes")
        }
        InputError::Limited { retry_after_ms } => ApiError::rate_limited(
            env,
            "terminal input is too fast",
            retry_after_ms.div_ceil(1000).max(1),
        ),
        InputError::TooManyClients => {
            known(ErrorCode::TerminalLimit, "too many devices are typing here")
        }
        InputError::Ended => known(ErrorCode::NotFound, "terminal has ended"),
        InputError::Revoked => known(ErrorCode::TerminalOff, "terminal is off for this device"),
        InputError::Stalled => {
            tracing::error!("terminal input stalled");

            known(ErrorCode::PersistenceFailed, NOT_TAKEN)
        }
        InputError::Io(message) => {
            tracing::error!(%message, "terminal input not delivered");

            known(ErrorCode::PersistenceFailed, NOT_TAKEN)
        }
    }
}

pub async fn post_resize(
    State(app): State<Arc<App>>,
    Extension(owner): Extension<DeviceOwner>,
    Path(id): Path<String>,
    body: Result<Json<ResizeTerminal>, JsonRejection>,
) -> Result<Json<OkReply>, ApiError> {
    let env = app.environment_id();
    let body = json_body(env, body)?;

    check_size(body.cols, body.rows).map_err(|error| ApiError::from_op(env, error))?;
    live(&app, &id)?
        .resize_for(owner.label(), body.cols, body.rows)
        .map_err(|error| {
            tracing::error!(%error, "terminal resize failed");

            ApiError::persistence(env, "resize failed")
        })?;

    Ok(Json(OkReply {
        environment_id: env,
    }))
}
