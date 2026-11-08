use std::sync::Arc;

use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use axum::routing::post;
use axum::{Json, Router};
use markhor_contract::pull_request_chat::OpenPrChat;
use markhor_contract::write::ConversationCreatedReply;

use crate::http::error::ApiError;
use crate::http::input::json_body;
use crate::http::pull_request_route_input::{number_of, project_scope};
use crate::http::pull_request_write_routes::stop_error;
use crate::http::write_routes::created_or_replayed;
use crate::pull_request::chat::open_pr_chat;
use crate::server_app::App;

pub async fn post_pr_chat(
    State(app): State<Arc<App>>,
    Path((project_id, number)): Path<(String, String)>,
    body: Result<Json<OpenPrChat>, JsonRejection>,
) -> Result<(StatusCode, Json<ConversationCreatedReply>), ApiError> {
    let env = app.environment_id();
    let body = json_body(env, body)?;
    let number = number_of(env, &number)?;
    let project = project_scope(&app, env, &project_id).await?;
    let result = open_pr_chat(&app, project.scope(), project.id, number, body).await;
    let reply = result.map_err(|stop| stop_error(env, stop))?;

    tracing::info!(number, replayed = reply.replayed, "pr chat opened");

    Ok((created_or_replayed(reply.replayed), Json(reply)))
}

pub fn pull_request_chat_router() -> Router<Arc<App>> {
    Router::new().route(
        "/projects/{project_id}/prs/{number}/chat",
        post(post_pr_chat),
    )
}
