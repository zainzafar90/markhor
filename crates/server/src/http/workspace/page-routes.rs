use std::path::{Path as FsPath, PathBuf};
use std::sync::Arc;
use std::time::Instant;

use axum::Json;
use axum::Router;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Path, State};
use axum::routing::post;
use markhor_contract::ids::ConversationId;
use markhor_contract::page_link::{PageLink, PageOpenRequest, PageRenewReply};
use markhor_contract::reply::ErrorCode;

use crate::files::media_links::is_link_id;
use crate::files::read::relative_file;
use crate::http::error::ApiError;
use crate::http::file_routes::{blocking, chat_root_of};
use crate::http::input::json_body;
use crate::http::write_routes::parse_id;
use crate::pages::links::{LIFE, PageTarget};
use crate::pages::read::{Page, read_page};
use crate::server_app::App;

fn gone(app: &App) -> ApiError {
    ApiError::new(
        Some(app.environment_id()),
        ErrorCode::NotFound,
        "no such page link",
    )
}

pub async fn read_in(app: &App, folder: PathBuf, relative: PathBuf) -> Result<Page, ApiError> {
    let env = app.environment_id();

    blocking(move || read_page(&folder, &relative))
        .await
        .map_err(|error| ApiError::from_op(env, error))
}

/* a moved or deleted chat ends its links */
pub async fn still_its_folder(app: &App, target: &PageTarget) -> Result<(), ApiError> {
    let conversation = ConversationId(parse_id(app.environment_id(), &target.conversation_id)?);
    let folder = chat_root_of(app, conversation).await?;

    if folder != target.folder {
        return Err(gone(app));
    }

    Ok(())
}

fn file_name(relative: &FsPath) -> String {
    relative
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_default()
}

pub async fn post_page(
    State(app): State<Arc<App>>,
    Path(conversation_id): Path<String>,
    body: Result<Json<PageOpenRequest>, JsonRejection>,
) -> Result<Json<PageLink>, ApiError> {
    let env = app.environment_id();
    let request = json_body(env, body)?;
    let relative = relative_file(&request.path).map_err(|error| ApiError::from_op(env, error))?;
    let conversation = ConversationId(parse_id(env, &conversation_id)?);
    let folder = chat_root_of(&app, conversation).await?;
    let page = read_in(&app, folder.clone(), relative.clone()).await?;
    let title = page.title.unwrap_or_else(|| file_name(&relative));
    let size = page.bytes.len() as u64;
    let target = PageTarget {
        conversation_id: conversation.to_string(),
        path: relative,
        folder,
    };
    let link_id = app
        .page_links
        .mint(target, Instant::now())
        .map_err(|reason| {
            tracing::error!(%reason, %conversation, "cannot mint a page link");

            ApiError::persistence(env, "cannot make a page link right now; retry")
        })?;

    Ok(Json(PageLink {
        url: format!("/page/{link_id}"),
        link_id,
        title,
        size,
        expires_in_secs: LIFE.as_secs(),
    }))
}

pub async fn post_page_renew(
    State(app): State<Arc<App>>,
    Path(link_id): Path<String>,
) -> Result<Json<PageRenewReply>, ApiError> {
    let found = is_link_id(&link_id)
        .then(|| app.page_links.find(&link_id, Instant::now()))
        .flatten();
    let target = found.ok_or_else(|| gone(&app))?;

    still_its_folder(&app, &target).await?;

    let (_, left) = app
        .page_links
        .renew(&link_id, Instant::now())
        .ok_or_else(|| gone(&app))?;

    Ok(Json(PageRenewReply {
        expires_in_secs: left.as_secs(),
    }))
}

pub fn page_link_router() -> Router<Arc<App>> {
    Router::new()
        .route("/conversations/{id}/pages", post(post_page))
        .route("/pages/{link_id}/renew", post(post_page_renew))
}
