use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use markhor_contract::draft_stash::{SaveStash, StashList, StashSaved, StashTaken};
use markhor_contract::ids::StashId;
use serde::Deserialize;
use uuid::Uuid;

use crate::composer::stash::{
    STASH_LIMIT, acknowledge_stash, list_stash, remove_stash, save_stash, take_stash,
};
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::server_app::App;

#[derive(Deserialize)]
pub struct SaveExpectation {
    expected_drop: Option<StashId>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RestoreRequest {
    request_id: Uuid,
}

async fn listed(app: &App) -> Result<Json<StashList>, ApiError> {
    let env = app.environment_id();
    let entries = app
        .store
        .read(|conn| list_stash(conn))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(StashList {
        environment_id: env,
        entries,
        limit: STASH_LIMIT,
    }))
}

pub async fn get_stash(State(app): State<Arc<App>>) -> Result<Json<StashList>, ApiError> {
    listed(&app).await
}

pub async fn post_stash(
    State(app): State<Arc<App>>,
    expected: Result<Query<SaveExpectation>, QueryRejection>,
    body: Result<Json<SaveStash>, JsonRejection>,
) -> Result<Json<StashSaved>, ApiError> {
    let env = app.environment_id();
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let Query(expected) = expected.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let saved = app
        .store
        .write(move |tx| save_stash(tx, &body, expected.expected_drop))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(
        bytes = saved.entry.bytes,
        dropped = saved.dropped.is_some(),
        "draft stashed"
    );

    Ok(Json(StashSaved {
        environment_id: env,
        entry: saved.entry,
        dropped: saved.dropped,
    }))
}

pub async fn post_stash_take(
    State(app): State<Arc<App>>,
    Path(stash_id): Path<String>,
    body: Result<Json<RestoreRequest>, JsonRejection>,
) -> Result<Json<StashTaken>, ApiError> {
    let env = app.environment_id();
    let stash_id = StashId(parse_id(env, &stash_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let text = app
        .store
        .write(move |tx| take_stash(tx, stash_id, body.request_id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(StashTaken {
        environment_id: env,
        stash_id,
        text,
    }))
}

pub async fn post_stash_ack(
    State(app): State<Arc<App>>,
    Path(stash_id): Path<String>,
    body: Result<Json<RestoreRequest>, JsonRejection>,
) -> Result<Json<StashList>, ApiError> {
    let env = app.environment_id();
    let stash_id = StashId(parse_id(env, &stash_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    app.store
        .write(move |tx| acknowledge_stash(tx, stash_id, body.request_id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    listed(&app).await
}

pub async fn post_stash_remove(
    State(app): State<Arc<App>>,
    Path(stash_id): Path<String>,
) -> Result<Json<StashList>, ApiError> {
    let env = app.environment_id();
    let stash_id = StashId(parse_id(env, &stash_id)?);

    app.store
        .write(move |tx| remove_stash(tx, stash_id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    listed(&app).await
}
