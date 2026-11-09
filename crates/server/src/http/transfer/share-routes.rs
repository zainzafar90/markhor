use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::response::Response;
use axum::routing::get;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use markhor_contract::share::{ShareExport, ShareFormat, ShareInclude, ShareRequest};
use serde::Deserialize;

use crate::attachment::serve::stored_file;
use crate::http::attachment_routes::respond;
use crate::http::error::ApiError;
use crate::http::write_routes::parse_id;
use crate::op_error::OpError;
use crate::server_app::App;
use crate::share::export::export_chat;
use crate::share::images::{Pick, pick_image};
use crate::share::read::read_chat;

/* a GET: never spends the write limit */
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

/* the range the export used */
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShareImageParams {
    #[serde(default)]
    from_ordinal: Option<u64>,
    #[serde(default)]
    to_ordinal: Option<u64>,
}

/* the nth image, within the 5 MiB gate */
pub async fn get_share_image(
    State(app): State<Arc<App>>,
    Path((conversation_id, index)): Path<(String, usize)>,
    params: Result<Query<ShareImageParams>, QueryRejection>,
) -> Result<Response, ApiError> {
    let env = app.environment_id();
    let chat = ConversationId(parse_id(env, &conversation_id)?);
    let Query(params) = params.map_err(|error| ApiError::invalid(env, error.body_text()))?;
    let source = read_chat(&app.store, chat)
        .await
        .map_err(|error| ApiError::from_op(env, error))?;
    let image = match pick_image(
        &source.blocks,
        params.from_ordinal,
        params.to_ordinal,
        index,
    ) {
        Pick::Found(image) => image,
        Pick::OverBudget => {
            return Err(ApiError::from_op(
                env,
                OpError::rejected(
                    ErrorCode::FileTooLarge,
                    "the export's images are over the 5 MiB limit",
                ),
            ));
        }
        Pick::Missing => {
            return Err(ApiError::from_op(
                env,
                OpError::not_found("no such image in this export"),
            ));
        }
    };

    stored_file(&app.uploads, image.attachment_id)
        .await
        .map(respond)
        .map_err(|error| ApiError::from_op(env, error))
}

pub fn share_router() -> Router<Arc<App>> {
    Router::new()
        .route("/conversations/{id}/share", get(get_share))
        .route(
            "/conversations/{id}/share/images/{index}",
            get(get_share_image),
        )
}
