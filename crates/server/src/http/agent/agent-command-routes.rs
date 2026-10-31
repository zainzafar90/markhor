use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use markhor_contract::agent_commands::AgentCommandsReply;
use markhor_contract::ids::ConversationId;

use crate::composer::chat_commands::chat_commands;
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::server_app::App;

pub async fn get_agent_commands(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<AgentCommandsReply>, ApiError> {
    let env = app.environment_id();
    let conversation = ConversationId(parse_id(env, &conversation_id)?);
    let (harness, listed) = chat_commands(&app, conversation)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(AgentCommandsReply {
        environment_id: env,
        harness,
        commands: listed.commands,
        fetched_at: listed.fetched_at,
        problem: listed.problem,
    }))
}
