use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::routing::get;
use serde::Deserialize;
use zenro_contract::ids::ConversationId;
use zenro_contract::share::{ShareExport, ShareFormat, ShareInclude, ShareRequest};

use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::server_app::App;
use crate::share::export::export_chat;

/* the request, flat: a read is a GET, so it never spends the write limit */
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareParams {
    format: ShareFormat,
    #[serde(default)]
    from_ordinal: Option<u64>,
    #[serde(default)]
    to_ordinal: Option<u64>,
    tools: bool,
    tool_output: bool,
    thinking: bool,
    images: bool,
    bookmarks: bool,
    utc_offset_minutes: i32,
    preview: bool,
}

impl ShareParams {
    fn into_request(self) -> ShareRequest {
        ShareRequest {
            format: self.format,
            from_ordinal: self.from_ordinal,
            to_ordinal: self.to_ordinal,
            include: ShareInclude {
                tools: self.tools,
                tool_output: self.tool_output,
                thinking: self.thinking,
                images: self.images,
                bookmarks: self.bookmarks,
            },
            utc_offset_minutes: self.utc_offset_minutes,
            preview: self.preview,
        }
    }
}

/* a read: nothing is stored, nothing leaves the machine */
pub async fn get_share(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    params: Result<Query<ShareParams>, QueryRejection>,
) -> Result<Json<ShareExport>, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Query(params) = params.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let home = std::env::var("HOME").map_err(|_| {
        tracing::error!("share export needs HOME to hide the home folder");
        ApiError::persistence(env, "the server's home folder is not known")
    })?;

    export_chat(&app.store, chat, params.into_request(), home)
        .await
        .map(Json)
        .map_err(|error| ApiError::from_op(env, error))
}

pub fn share_router() -> Router<Arc<App>> {
    Router::new().route("/conversations/{id}/share", get(get_share))
}
