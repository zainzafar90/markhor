use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::{JsonRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::StatusCode;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::session_import::{
    ImportSession, ImportStatusReply, SessionImportedReply, SessionList,
};
use markhor_contract::session_scan::ImportCandidates;
use markhor_contract::todo_list::TodoListReply;
use serde::Deserialize;

use crate::http::error::ApiError;
use crate::http::query_number::empty_as_none;
use crate::http::write_routes::{created_or_replayed, parse_id};
use crate::import::candidates::scan_candidates;
use crate::import::list::{ListRequest, PAGE_LIMIT, list_sessions};
use crate::import::session::import_session;
use crate::import::status::import_status;
use crate::server_app::App;
use crate::todo::read::{read_explanation, read_todos};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SessionParams {
    pub harness: Harness,
    #[serde(default)]
    pub cursor: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub limit: Option<usize>,
}

pub async fn get_sessions(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
    params: Result<Query<SessionParams>, QueryRejection>,
) -> Result<Json<SessionList>, ApiError> {
    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &project_id)?);
    let Query(params) = params.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let request = ListRequest {
        project_id,
        harness: params.harness,
        cursor: params.cursor.filter(|cursor| !cursor.is_empty()),
        limit: params.limit.unwrap_or(PAGE_LIMIT),
    };

    list_sessions(&app, request)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

/* a user action: opening the import step */
pub async fn get_import_candidates(
    State(app): State<Arc<App>>,
) -> Result<Json<ImportCandidates>, ApiError> {
    scan_candidates(&app)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(app.environment_id(), error))
}

pub async fn post_session_import(
    State(app): State<Arc<App>>,
    Path(project_id): Path<String>,
    body: Result<Json<ImportSession>, JsonRejection>,
) -> Result<(StatusCode, Json<SessionImportedReply>), ApiError> {
    let env = app.environment_id();
    let project_id = ProjectId(parse_id(env, &project_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let reply = import_session(&app, project_id, body)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let fresh = !reply.replayed && !reply.already_imported;

    Ok((created_or_replayed(!fresh), Json(reply)))
}

pub async fn get_import(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<ImportStatusReply>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);

    import_status(&app, conversation_id)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_todos(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<TodoListReply>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let (seq, items, explanation) = app
        .store
        .read(move |conn| {
            let (seq, items) = read_todos(conn, conversation_id)?;

            Ok((seq, items, read_explanation(conn, seq)?))
        })
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(TodoListReply {
        environment_id: env,
        conversation_id,
        seq,
        items,
        explanation,
    }))
}
