use std::sync::Arc;

use axum::Router;
use axum::body::Bytes;
use axum::extract::{DefaultBodyLimit, State};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::routing::post;
use serde_json::{Value, json};

use crate::mcp::call::run_tool;
use crate::mcp::guard::{Refusal, check_headers};
use crate::mcp::project_tools::read_project_tools;
use crate::mcp::protocol::{initialize_result, protocol_for};
use crate::mcp::rpc::{
    INTERNAL_ERROR, INVALID_PARAMS, Incoming, METHOD_NOT_FOUND, error, parse, result, tool_result,
};
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_catalog::tools_list;
use crate::server_app::App;

/* a 64 KiB message grows when JSON-escaped */
const MAX_BODY_BYTES: usize = 512 * 1024;

pub fn mcp_router(app: Arc<App>) -> Router {
    Router::new()
        .route("/mcp", post(post_mcp).get(not_allowed).delete(not_allowed))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .with_state(app)
}

async fn not_allowed() -> Response {
    let mut response = StatusCode::METHOD_NOT_ALLOWED.into_response();

    response
        .headers_mut()
        .insert(header::ALLOW, HeaderValue::from_static("POST"));

    response
}

fn unauthorized() -> Response {
    let mut response = StatusCode::UNAUTHORIZED.into_response();

    response
        .headers_mut()
        .insert(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"));

    response
}

fn json_reply(value: Value) -> Response {
    (StatusCode::OK, axum::Json(value)).into_response()
}

async fn post_mcp(State(app): State<Arc<App>>, headers: HeaderMap, body: Bytes) -> Response {
    let token = match check_headers(&headers) {
        Ok(token) => token,
        Err(Refusal::NotLoopback) => return StatusCode::FORBIDDEN.into_response(),
        Err(Refusal::NoToken) => return unauthorized(),
    };
    let Some(scope) = app.mcp.resolve(token) else {
        return unauthorized();
    };

    match parse(&body) {
        Err(reply) => json_reply(reply),
        Ok(Incoming::Notification { .. }) => StatusCode::ACCEPTED.into_response(),
        Ok(Incoming::Request { id, method, params }) => {
            let scope = if method == "initialize" {
                match app.mcp.begin_session(token) {
                    Some(fresh) => fresh,
                    None => return unauthorized(),
                }
            } else {
                scope
            };

            json_reply(answer(&app, scope, id, &method, params).await)
        }
    }
}

async fn answer(app: &Arc<App>, scope: McpScope, id: Value, method: &str, params: Value) -> Value {
    match method {
        "initialize" => result(id, initialize_result(protocol_for(&params))),
        "ping" => result(id, json!({})),
        "tools/list" => list_tools(app, scope, id).await,
        "tools/call" => call(app, scope, id, params).await,
        _ => error(id, METHOD_NOT_FOUND, "unknown method"),
    }
}

async fn list_tools(app: &Arc<App>, scope: McpScope, id: Value) -> Value {
    let project = scope.project_id;

    match app
        .store
        .read(move |conn| read_project_tools(conn, project))
        .await
    {
        Ok(on) => result(id, tools_list(on)),
        Err(failure) => {
            tracing::error!(%failure, "mcp tools/list could not read the project switches");

            error(id, INTERNAL_ERROR, "could not list tools; retry")
        }
    }
}

async fn call(app: &Arc<App>, scope: McpScope, id: Value, params: Value) -> Value {
    let Some(name) = params.get("name").and_then(Value::as_str) else {
        return error(id, INVALID_PARAMS, "tools/call needs a tool name");
    };
    let arguments = params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}));
    let reply = run_tool(app, scope, name, arguments, &id).await;

    result(id, tool_result(reply.text, reply.is_error))
}
