use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::{get, post};
use markhor_contract::handoff::{HandoffPreview, SwitchAgentReply, SwitchAgentRequest};
use markhor_contract::ids::ConversationId;

use crate::handoff::preview::preview_handoff;
use crate::handoff::switch::switch_agent;
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;

pub async fn post_agent(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<SwitchAgentRequest>, JsonRejection>,
) -> Reply<SwitchAgentReply> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = switch_agent(&app.store, &app.submit.adapters, chat, body).await;

    if let Err(error) = &result {
        tracing::info!(conversation_id = %chat, code = ?error.code(), "agent switch refused");
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    tracing::info!(conversation_id = %chat, changed = reply.changed, "agent switch");

    Ok((StatusCode::OK, Json(reply)))
}

/* a GET: never spends the write limit */
pub async fn get_handoff(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<HandoffPreview>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);

    preview_handoff(&app.store, chat)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub fn handoff_router() -> Router<Arc<App>> {
    Router::new()
        .route("/conversations/{id}/agent", post(post_agent))
        .route("/conversations/{id}/handoff", get(get_handoff))
}
