use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use markhor_contract::chat_find::ChatFindResults;
use markhor_contract::ids::ConversationId;
use markhor_contract::timeline::{TimelineTurns, TurnPreview};
use serde::Deserialize;

use crate::find::query::parse_find;
use crate::find::read::find_in_chat;
use crate::http::error::ApiError;
use crate::http::query_number::empty_as_none;
use crate::http::write_routes::parse_id;
use crate::server_app::App;
use crate::timeline::preview::read_preview;
use crate::timeline::turns::{parse_slots, read_turns};

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FindParams {
    #[serde(default)]
    pub q: Option<String>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TurnsParams {
    #[serde(default, deserialize_with = "empty_as_none")]
    pub slots: Option<u32>,
}

pub async fn get_find(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    params: Result<Query<FindParams>, QueryRejection>,
) -> Result<Json<ChatFindResults>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Query(params) = params.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let query = parse_find(params.q.as_deref()).map_err(|error| ApiError::from_op(env, error))?;

    find_in_chat(&app.store, conversation_id, query)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_turns(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    params: Result<Query<TurnsParams>, QueryRejection>,
) -> Result<Json<TimelineTurns>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Query(params) = params.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let slots = parse_slots(params.slots).map_err(|error| ApiError::from_op(env, error))?;

    read_turns(&app.store, conversation_id, slots)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub async fn get_turn_preview(
    State(app): State<Arc<App>>,
    Path((conversation_id, ordinal)): Path<(String, String)>,
) -> Result<Json<TurnPreview>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let ordinal: u64 = ordinal
        .parse()
        .map_err(|_| ApiError::invalid(env, "ordinal must be an unsigned integer"))?;

    read_preview(&app.store, conversation_id, ordinal)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}
