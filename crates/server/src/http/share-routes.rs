use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::post;
use zenro_contract::ids::ConversationId;
use zenro_contract::share::{ShareExport, ShareRequest};

use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::server_app::App;
use crate::share::export::export_chat;

/* a read: nothing is stored, nothing leaves the machine */
pub async fn post_share(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<ShareRequest>, JsonRejection>,
) -> Result<Json<ShareExport>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Json(request) = body.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let home = std::env::var("HOME").map_err(|_| {
        tracing::error!("share export needs HOME to hide the home folder");
        ApiError::persistence(env, "the server's home folder is not known")
    })?;

    export_chat(&app.store, chat, request, home)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub fn share_router() -> Router<Arc<App>> {
    Router::new().route("/conversations/{id}/share", post(post_share))
}
