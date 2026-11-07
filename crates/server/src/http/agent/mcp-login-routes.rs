use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use markhor_contract::ids::ConversationId;
use markhor_contract::mcp_server_state::McpLoginReply;

use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::server_app::App;
use crate::usage::chat_mcp_login::chat_mcp_login;

pub async fn post_mcp_authenticate(
    State(app): State<Arc<App>>,
    Path((conversation_id, server)): Path<(String, String)>,
) -> Result<Json<McpLoginReply>, ApiError> {
    let env = app.environment_id();
    let conversation = ConversationId(parse_id(env, &conversation_id)?);
    let authorization_url = chat_mcp_login(&app, conversation, &server)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;

    Ok(Json(McpLoginReply {
        environment_id: env,
        authorization_url,
    }))
}
