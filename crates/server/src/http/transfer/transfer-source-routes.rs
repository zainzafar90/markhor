use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use markhor_contract::ids::{ConversationId, TransferId};
use markhor_contract::transfer_inbox::FinishMove;
use markhor_contract::transfer_manifest::{BlocksPage, LockRequest, Locked};
use markhor_contract::transfer_steps::SourceFacts;
use markhor_contract::write::OkReply;
use serde::Deserialize;

use crate::http::error::ApiError;
use crate::http::input::{json_body, query_params};
use crate::http::write_routes::parse_id;
use crate::server_app::App;
use crate::transfer::files::parse_file_name;
use crate::transfer::source_blocks::read_page;
use crate::transfer::source_files::read_chunk;
use crate::transfer::source_lock::{finish_source, lock_source, preview_source, unlock_source};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct After {
    after: u64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Range {
    offset: u64,
    len: u64,
}

fn ids(app: &App, transfer: &str, chat: &str) -> Result<(TransferId, ConversationId), ApiError> {
    let env = app.environment_id();

    Ok((
        TransferId(parse_id(env, transfer)?),
        ConversationId(parse_id(env, chat)?),
    ))
}

async fn post_plan(
    State(app): State<Arc<App>>,
    Path((transfer, chat)): Path<(String, String)>,
) -> Result<Json<SourceFacts>, ApiError> {
    let (tid, chat) = ids(&app, &transfer, &chat)?;

    preview_source(&app, tid, chat)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(app.environment_id(), error))
}

async fn post_lock(
    State(app): State<Arc<App>>,
    Path((transfer, chat)): Path<(String, String)>,
    body: Result<Json<LockRequest>, JsonRejection>,
) -> Result<Json<Locked>, ApiError> {
    let env = app.environment_id();
    let (tid, chat) = ids(&app, &transfer, &chat)?;
    let request = json_body(env, body)?;

    lock_source(&app, tid, chat, &request.target_name)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn get_blocks(
    State(app): State<Arc<App>>,
    Path((transfer, chat)): Path<(String, String)>,
    query: Result<Query<After>, QueryRejection>,
) -> Result<Json<BlocksPage>, ApiError> {
    let env = app.environment_id();
    let (tid, chat) = ids(&app, &transfer, &chat)?;
    let after = query_params(env, query)?.after;
    let windows = app.transfers.windows.clone();

    app.store
        .read(move |conn| read_page(conn, &windows.of(conn, tid, chat)?, after))
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn get_file(
    State(app): State<Arc<App>>,
    Path((transfer, name)): Path<(String, String)>,
    query: Result<Query<Range>, QueryRejection>,
) -> Result<Response, ApiError> {
    let env = app.environment_id();
    let tid = TransferId(parse_id(env, &transfer)?);
    let range = query_params(env, query)?;
    let name = parse_file_name(&name).map_err(|error| ApiError::from_op(env, error))?;
    let bytes = read_chunk(&app, tid, name, range.offset, range.len)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let mut response = (StatusCode::OK, Body::from(bytes)).into_response();

    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static("application/octet-stream"),
    );

    Ok(response)
}

async fn post_unlock(
    State(app): State<Arc<App>>,
    Path((transfer, chat)): Path<(String, String)>,
) -> Result<Json<OkReply>, ApiError> {
    let env = app.environment_id();
    let (tid, chat) = ids(&app, &transfer, &chat)?;

    unlock_source(&app, tid, chat)
        .await
        .map(|()| {
            Json(OkReply {
                environment_id: env,
            })
        })
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_finish(
    State(app): State<Arc<App>>,
    Path((transfer, chat)): Path<(String, String)>,
    body: Result<Json<FinishMove>, JsonRejection>,
) -> Result<Json<OkReply>, ApiError> {
    let env = app.environment_id();
    let (tid, chat) = ids(&app, &transfer, &chat)?;
    let finish = json_body(env, body)?;

    finish_source(&app, tid, chat, finish)
        .await
        .map(|()| {
            Json(OkReply {
                environment_id: env,
            })
        })
        .map_err(|error| ApiError::from_op(env, error))
}

/* source machine answers these; hub drives them */
pub fn source_router() -> Router<Arc<App>> {
    Router::new()
        .route("/transfers/{id}/source/{chat}/plan", post(post_plan))
        .route("/transfers/{id}/source/{chat}/lock", post(post_lock))
        .route("/transfers/{id}/source/{chat}/blocks", get(get_blocks))
        .route("/transfers/{id}/source-file/{name}", get(get_file))
        .route("/transfers/{id}/source/{chat}/unlock", post(post_unlock))
        .route("/transfers/{id}/source/{chat}/finish", post(post_finish))
}
