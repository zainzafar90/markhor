use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, header};
use axum::response::IntoResponse;
use markhor_contract::block::{Block, BlockPage, ConversationList};
use markhor_contract::ids::{BlobId, ConversationId};
use markhor_contract::reply::EnvironmentInfo;
use markhor_contract::search::SearchResults;
use serde::Deserialize;

use crate::acp::reload::list_acp_agents;
use crate::conversation::list::list_conversations;
use crate::history::blob_read::read_blob;
use crate::history::block_one::read_block;
use crate::history::block_page::read_block_page;
use crate::http::error::ApiError;
use crate::http::machine_name::machine_name;
use crate::http::query_number::empty_as_none;
use crate::http::subagent_stoppable::gate_can_stop;
use crate::http::summary_wire::reads_outcome;
use crate::http::write_routes::parse_id;
use crate::import::status::import_status;
use crate::queue::skip::queue_skip;
use crate::search::query::parse_search;
use crate::search::read::search_blocks;
use crate::server_app::App;
use crate::todo::read::read_todo_reply;

const MAX_BLOB_ID_LEN: usize = 128;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageQuery {
    #[serde(default, deserialize_with = "empty_as_none")]
    pub before: Option<u64>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub limit: Option<u32>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SearchParams {
    #[serde(default)]
    pub q: Option<String>,
    #[serde(default)]
    pub conversation_id: Option<String>,
    #[serde(default, deserialize_with = "empty_as_none")]
    pub limit: Option<u32>,
}

pub async fn get_environment(State(app): State<Arc<App>>) -> Json<EnvironmentInfo> {
    let meta = app.store.meta();
    let seq = *app.store.subscribe_head().borrow();
    /* reload first so harnesses include acp */
    let acp_agents = list_acp_agents(&app.submit.adapters, &app.data_dir).await;

    Json(EnvironmentInfo {
        environment_id: meta.environment_id,
        journal_generation: meta.journal_generation,
        seq,
        harnesses: app.submit.adapters.harnesses(),
        steer_harnesses: app.submit.adapters.steer_harnesses(),
        reference_harnesses: Some(app.submit.adapters.reference_harnesses()),
        acp_agents,
        machine_name: machine_name(),
        home_dir: app.roots.home.to_str().map(str::to_owned),
    })
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ListQuery {
    #[serde(default, deserialize_with = "empty_as_none")]
    pub archived: Option<bool>,
}

pub async fn get_conversations(
    State(app): State<Arc<App>>,
    headers: HeaderMap,
    query: Result<Query<ListQuery>, QueryRejection>,
) -> Result<Json<ConversationList>, ApiError> {
    let env = app.environment_id();
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    list_conversations(
        &app.store,
        query.archived.unwrap_or(false),
        reads_outcome(&headers),
    )
    .await
    .map(Json)
    .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_blocks(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Json<BlockPage>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Query(query) = query.map_err(|error| ApiError::invalid(env, error.body_text()))?;

    let mut page = read_block_page(&app.store, conversation_id, query.before, query.limit)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    if query.before.is_none() {
        page.queue_skip = queue_skip(
            &app.store,
            &app.folder_locks,
            &app.checkpoints,
            conversation_id,
        )
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
        page.import = import_status(&app, conversation_id)
            .await
            .map_err(|error| ApiError::from_op(env, error))?
            .import;
        page.todos = Some(
            app.store
                .read(move |conn| read_todo_reply(conn, env, conversation_id))
                .await
                .map_err(|error| ApiError::from_op(env, error))?,
        );
    }

    gate_can_stop(&mut page.blocks, &app.submit.active_runs);

    Ok(Json(page))
}

pub async fn get_block(
    State(app): State<Arc<App>>,
    Path((conversation_id, block_id)): Path<(String, String)>,
) -> Result<Json<Block>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);

    let mut block = read_block(&app.store, conversation_id, block_id)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    gate_can_stop(std::slice::from_mut(&mut block), &app.submit.active_runs);

    Ok(Json(block))
}

pub async fn get_search(
    State(app): State<Arc<App>>,
    params: Result<Query<SearchParams>, QueryRejection>,
) -> Result<Json<SearchResults>, ApiError> {
    let env = app.environment_id();
    let Query(params) = params.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let conversation_id = match params.conversation_id.as_deref() {
        None | Some("") => None,
        Some(text) => Some(ConversationId(parse_id(env, text)?)),
    };
    let query = parse_search(params.q.as_deref(), conversation_id, params.limit)
        .map_err(|error| ApiError::from_op(env, error))?;

    search_blocks(&app.store, query)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_blob(
    State(app): State<Arc<App>>,
    Path(blob_id): Path<String>,
) -> Result<impl IntoResponse, ApiError> {
    let env = app.environment_id();
    let well_formed = blob_id.len() <= MAX_BLOB_ID_LEN
        && blob_id
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-');

    if !well_formed {
        return Err(ApiError::invalid(env, "blob id is malformed"));
    }

    let content = read_blob(&app.store, BlobId(blob_id))
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok((
        [(header::CONTENT_TYPE, "text/plain; charset=utf-8")],
        content,
    ))
}
