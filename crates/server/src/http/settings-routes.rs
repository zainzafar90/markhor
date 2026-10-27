use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use zenro_contract::chat_settings::{ChatSettings, ChatSettingsReply};
use zenro_contract::ids::ConversationId;

use crate::conversation::settings::change_settings;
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
    let _after_any_launch = app.mcp.lowering().await;
    let result = change_settings(&app.store, conversation_id, body).await;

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
