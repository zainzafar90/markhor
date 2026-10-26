use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::body::Bytes;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::routing::{get, post, put};
use serde::Deserialize;
use zenro_contract::ids::TransferId;
use zenro_contract::transfer_inbox::{BeginInbox, CommitInbox, InboxStatus, StageBlocks};
use zenro_contract::transfer_steps::{FILE_CHUNK_BYTES, TargetFacts, TargetQuery};
use zenro_contract::write::OkReply;

use crate::http::error::ApiError;
use crate::http::input::{json_body, query_params};
use crate::http::write_routes::parse_id;
use crate::server_app::App;
use crate::transfer::commit::commit_inbox;
use crate::transfer::files::parse_file_name;
use crate::transfer::inbox::status_of;
use crate::transfer::target_abort::abort_inbox;
use crate::transfer::target_begin::begin_inbox;
use crate::transfer::target_plan::plan_target;
use crate::transfer::target_stage::{apply_inbox, put_file, stage_blocks};

/* a manifest or a page of blocks; one oversized block still fits */
const JSON_BODY: usize = 16 * 1024 * 1024;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Offset {
    offset: u64,
}

fn tid(app: &App, text: &str) -> Result<TransferId, ApiError> {
    parse_id(app.environment_id(), text).map(TransferId)
}

async fn post_plan(
    State(app): State<Arc<App>>,
    body: Result<Json<TargetQuery>, JsonRejection>,
) -> Result<Json<TargetFacts>, ApiError> {
    let env = app.environment_id();
    let query = json_body(env, body)?;

    plan_target(&app, &query)
        .await
        .map(|(facts, _)| Json(facts))
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_begin(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<BeginInbox>, JsonRejection>,
) -> Result<Json<InboxStatus>, ApiError> {
    let env = app.environment_id();
    let begin = json_body(env, body)?;

    begin_inbox(&app, tid(&app, &id)?, begin)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_blocks(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<StageBlocks>, JsonRejection>,
) -> Result<Json<InboxStatus>, ApiError> {
    let env = app.environment_id();
    let page = json_body(env, body)?;

    stage_blocks(&app, tid(&app, &id)?, page)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn put_target_file(
    State(app): State<Arc<App>>,
    Path((id, name)): Path<(String, String)>,
    query: Result<Query<Offset>, QueryRejection>,
    bytes: Bytes,
) -> Result<Json<OkReply>, ApiError> {
    let env = app.environment_id();
    let offset = query_params(env, query)?.offset;
    let name = parse_file_name(&name).map_err(|error| ApiError::from_op(env, error))?;

    put_file(&app, tid(&app, &id)?, name, offset, bytes.to_vec())
        .await
        .map(|()| {
            Json(OkReply {
                environment_id: env,
            })
        })
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_apply(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<InboxStatus>, ApiError> {
    let env = app.environment_id();

    apply_inbox(&app, tid(&app, &id)?)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_commit(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
    body: Result<Json<CommitInbox>, JsonRejection>,
) -> Result<Json<InboxStatus>, ApiError> {
    let env = app.environment_id();
    let commit = json_body(env, body)?;

    commit_inbox(&app, tid(&app, &id)?, commit)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

async fn post_abort(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<InboxStatus>, ApiError> {
    let env = app.environment_id();

    abort_inbox(&app, tid(&app, &id)?)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

/* a GET: never spends the write limit */
async fn get_status(
    State(app): State<Arc<App>>,
    Path(id): Path<String>,
) -> Result<Json<InboxStatus>, ApiError> {
    let env = app.environment_id();
    let id = tid(&app, &id)?;

    app.store
        .read(move |conn| status_of(conn, env, id))
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

/* the machine that receives the chat answers these; the hub drives them */
pub fn target_router() -> Router<Arc<App>> {
    Router::new()
        .route("/transfers/target-plan", post(post_plan))
        .route(
            "/transfers/{id}/target/begin",
            post(post_begin).layer(DefaultBodyLimit::max(JSON_BODY)),
        )
        .route(
            "/transfers/{id}/target/blocks",
            post(post_blocks).layer(DefaultBodyLimit::max(JSON_BODY)),
        )
        .route(
            "/transfers/{id}/target-file/{name}",
            put(put_target_file).layer(DefaultBodyLimit::max(FILE_CHUNK_BYTES as usize)),
        )
        .route("/transfers/{id}/target/apply", post(post_apply))
        .route("/transfers/{id}/target/commit", post(post_commit))
        .route("/transfers/{id}/target/abort", post(post_abort))
        .route("/transfers/{id}/target/status", get(get_status))
}
