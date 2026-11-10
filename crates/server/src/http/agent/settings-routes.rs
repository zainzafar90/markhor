use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use markhor_contract::agent_options::AgentOptionsChange;
use markhor_contract::chat_settings::{ChatSettings, ChatSettingsReply};
use markhor_contract::ids::ConversationId;

use crate::conversation::settings_gated::{change_agent_options, change_settings_gated};
use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;

pub async fn post_settings(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<ChatSettings>, JsonRejection>,
) -> Reply<ChatSettingsReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result =
        change_settings_gated(&app.store, &app.mcp, &app.warm, conversation_id, body).await;

    match &result {
        Ok(reply) => tracing::info!(
            %conversation_id,
            subagents = reply.subagents.as_str(),
            default_model = %reply.default_model,
            permission_mode = reply.permission_mode.as_str(),
            plan = reply.plan.as_str(),
            effort = %reply.effort,
            replayed = reply.replayed,
            uncached_reread = reply.uncached_reread,
            "chat settings applied"
        ),
        Err(error) => {
            tracing::info!(%conversation_id, code = ?error.code(), "chat settings not applied")
        }
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn post_agent_options(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<AgentOptionsChange>, JsonRejection>,
) -> Reply<ChatSettingsReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(body) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = change_agent_options(&app.store, &app.warm, conversation_id, body).await;

    match &result {
        Ok(reply) => tracing::info!(
            %conversation_id,
            fast_mode = ?reply.agent_options.fast_mode,
            thinking = ?reply.agent_options.thinking,
            replayed = reply.replayed,
            "chat agent options applied"
        ),
        Err(error) => {
            tracing::info!(%conversation_id, code = ?error.code(), "chat agent options not applied")
        }
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

pub fn agent_options_router() -> Router<Arc<App>> {
    Router::new().route(
        "/conversations/{id}/agent-options",
        post(post_agent_options),
    )
}
