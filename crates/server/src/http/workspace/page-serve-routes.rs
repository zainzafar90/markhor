use std::sync::Arc;
use std::time::Instant;

use axum::Router;
use axum::body::Body;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, header};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use markhor_contract::reply::ErrorCode;

use crate::files::media_links::is_link_id;
use crate::http::error::ApiError;
use crate::http::page_routes::{read_in, still_its_folder};
use crate::http::page_serve_refusal::{
    PageAsk, PageQuery, Refusal, admitted, ask_of, framed_only, refused,
};
use crate::pages::headers::{content_allowlist, content_policy, frame_ancestors, page_headers};
use crate::pages::links::PageTarget;
use crate::pages::wrapper::{content_source, wrapper_html, wrapper_policy};
use crate::server_app::App;

#[derive(Clone)]
pub struct PageServe {
    app: Arc<App>,
    ancestors: Arc<str>,
}

type IdPart = Result<Path<String>, PathRejection>;
type QueryPart = Result<Query<PageQuery>, QueryRejection>;

/* misses spend their own bucket, not reads' */
fn live_target(app: &App, id: IdPart) -> Result<(String, PageTarget), Refusal> {
    let found = id
        .ok()
        .filter(|Path(id)| is_link_id(id))
        .and_then(|Path(id)| app.page_links.find(&id, Instant::now()).map(|t| (id, t)));

    if let Some(found) = found {
        return Ok(found);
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

/* the trusted frame around the agent's bytes */
fn wrapper(
    serve: &PageServe,
    headers: &HeaderMap,
    id: IdPart,
    query: QueryPart,
) -> Result<Response, Refusal> {
    let app = &serve.app;
    let (id, _) = live_target(app, id)?;
    let ask = ask_of(query)?;
    let mode = ask.mode;

    if ask.ticket.is_some() {
        return Err(Refusal::Bad);
    }

    admitted(app.page_links.reads.check())?;

    let ticket = app
        .page_links
        .tickets
        .issue(&id, mode, Instant::now())
        .map_err(|error| {
            tracing::error!(%error, "cannot issue a page frame ticket");

            Refusal::Failed
        })?;

    let host = headers
        .get(header::HOST)
        .and_then(|value| value.to_str().ok());
    let policy = wrapper_policy(mode, &serve.ancestors, &content_source(host, &id));
    let mut response = Body::from(wrapper_html(&id, mode, &ticket)).into_response();

    page_headers(response.headers_mut(), policy);

    Ok(response)
}

async fn content(
    app: &App,
    headers: &HeaderMap,
    id: IdPart,
    query: QueryPart,
) -> Result<Response, Refusal> {
    framed_only(headers)?;

    let (id, target) = live_target(app, id)?;
    let PageAsk { mode, ticket } = ask_of(query)?;

    admitted(app.page_links.reads.check())?;

    let ticket = ticket.ok_or(Refusal::Bad)?;

    if !app
        .page_links
        .tickets
        .redeem(&ticket, &id, mode, Instant::now())
    {
        return Err(Refusal::Gone);
    }
    still_its_folder(app, &target)
        .await
        .map_err(|error| refusal_of(&error, &target))?;

    let page = read_in(app, target.folder.clone(), target.path.clone())
        .await
        .map_err(|error| refusal_of(&error, &target))?;
    let mut response = Body::from(page.bytes).into_response();

    page_headers(
        response.headers_mut(),
        HeaderValue::from_static(content_policy(mode)),
    );
    content_allowlist(response.headers_mut());

    Ok(response)
}

/* no bearer or cookies: the id authorizes */
async fn get_wrapper(
    State(state): State<PageServe>,
    headers: HeaderMap,
    id: IdPart,
    query: QueryPart,
) -> Response {
    wrapper(&state, &headers, id, query).unwrap_or_else(refused)
}

async fn get_content(
    State(state): State<PageServe>,
    headers: HeaderMap,
    id: IdPart,
    query: QueryPart,
) -> Response {
    content(&state.app, &headers, id, query)
        .await
        .unwrap_or_else(refused)
}

pub fn page_router(app: Arc<App>, origins: &[HeaderValue]) -> Router {
    let state = PageServe {
        app,
        ancestors: frame_ancestors(origins).into(),
    };

    Router::new()
        .route("/page/{id}", get(get_wrapper))
        .route("/page/{id}/content", get(get_content))
        .with_state(state)
}
