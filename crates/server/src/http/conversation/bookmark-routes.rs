use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use markhor_contract::bookmark::{BookmarkChange, BookmarkList, BookmarkReply};
use markhor_contract::ids::ConversationId;

use crate::http::error::ApiError;
use crate::http::write_routes::{Reply, parse_id};
use crate::server_app::App;
use crate::timeline::bookmark::set_bookmark;
use crate::timeline::bookmark_list::list_bookmarks;

pub async fn post_bookmark(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<BookmarkChange>, JsonRejection>,
) -> Reply<BookmarkReply> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);
    let Json(change) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let result = set_bookmark(&app.store, conversation_id, change).await;

    if let Err(error) = &result {
        tracing::info!(%conversation_id, code = ?error.code(), "bookmark not changed");
    }

    let reply = result.map_err(|error| ApiError::from_op(env, error))?;

    Ok((StatusCode::OK, Json(reply)))
}

pub async fn get_bookmarks(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
) -> Result<Json<BookmarkList>, ApiError> {
    let env = app.environment_id();
    let conversation_id = ConversationId(parse_id(env, &conversation_id)?);

    list_bookmarks(&app.store, conversation_id)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}
