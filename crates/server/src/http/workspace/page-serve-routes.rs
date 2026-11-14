use std::sync::Arc;
use std::time::Instant;

use axum::Router;
use axum::body::Body;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use markhor_contract::reply::ErrorCode;
use serde::Deserialize;

use crate::access::rate_limit::Admission;
use crate::files::media_links::is_link_id;
use crate::http::error::ApiError;
use crate::http::page_routes::{read_in, still_its_folder};
use crate::pages::headers::{PageMode, guard_headers, page_headers, policy_value};
use crate::pages::links::PageTarget;
use crate::server_app::App;

#[derive(Clone)]
pub struct PageServe {
    app: Arc<App>,
    play: HeaderValue,
    still: HeaderValue,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PageQuery {
    #[serde(default)]
    still: Option<u8>,
}

/* no detail: an id is a credential */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Refusal {
    Gone,
    Bad,
    Limited(u64),
    Failed,
}

fn refused(refusal: Refusal) -> Response {
    let status = match refusal {
        Refusal::Gone => StatusCode::NOT_FOUND,
        Refusal::Bad => StatusCode::BAD_REQUEST,
        Refusal::Limited(_) => StatusCode::TOO_MANY_REQUESTS,
        Refusal::Failed => StatusCode::SERVICE_UNAVAILABLE,
    };
    let mut response = status.into_response();

    guard_headers(response.headers_mut());

    if let Refusal::Limited(secs) = refusal {
        response
            .headers_mut()
            .insert(header::RETRY_AFTER, HeaderValue::from(secs));
    }

    response
}

fn admitted(admission: Admission) -> Result<(), Refusal> {
    match admission {
        Admission::Allowed => Ok(()),
        Admission::Limited { retry_after_secs } => Err(Refusal::Limited(retry_after_secs)),
    }
}

fn mode_of(query: Result<Query<PageQuery>, QueryRejection>) -> Result<PageMode, Refusal> {
    match query.map(|Query(each)| each.still) {
        Ok(None) => Ok(PageMode::Play),
        Ok(Some(1)) => Ok(PageMode::Still),
        _ => Err(Refusal::Bad),
    }
}

/* misses spend their own bucket, not reads' */
fn live_target(app: &App, id: Result<Path<String>, PathRejection>) -> Result<PageTarget, Refusal> {
    let found = id
        .ok()
        .filter(|Path(id)| is_link_id(id))
        .and_then(|Path(id)| app.page_links.find(&id, Instant::now()));

    if let Some(target) = found {
        return Ok(target);
    }

    admitted(app.page_links.misses.check())?;

    Err(Refusal::Gone)
}

fn refusal_of(error: &ApiError, target: &PageTarget) -> Refusal {
    if error.code != ErrorCode::PersistenceFailed {
        return Refusal::Gone;
    }

    tracing::error!(conversation_id = %target.conversation_id, message = %error.message, "cannot serve a page");

    Refusal::Failed
}

async fn serve(
    serve: &PageServe,
    id: Result<Path<String>, PathRejection>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Result<Response, Refusal> {
    let app = &serve.app;
    let target = live_target(app, id)?;
    let mode = mode_of(query)?;

    admitted(app.page_links.reads.check())?;
    still_its_folder(app, &target)
        .await
        .map_err(|error| refusal_of(&error, &target))?;

    let page = read_in(app, target.folder.clone(), target.path.clone())
        .await
        .map_err(|error| refusal_of(&error, &target))?;
    let policy = match mode {
        PageMode::Play => serve.play.clone(),
        PageMode::Still => serve.still.clone(),
    };
    let mut response = Body::from(page.bytes).into_response();

    page_headers(response.headers_mut(), policy);

    Ok(response)
}

/* no bearer, cookie or CORS: the id is the credential */
async fn get_page(
    State(state): State<PageServe>,
    id: Result<Path<String>, PathRejection>,
    query: Result<Query<PageQuery>, QueryRejection>,
) -> Response {
    serve(&state, id, query).await.unwrap_or_else(refused)
}

pub fn page_router(app: Arc<App>, origins: &[HeaderValue]) -> Router {
    let state = PageServe {
        app,
        play: policy_value(PageMode::Play, origins),
        still: policy_value(PageMode::Still, origins),
    };

    Router::new()
        .route("/page/{id}", get(get_page))
        .with_state(state)
}
