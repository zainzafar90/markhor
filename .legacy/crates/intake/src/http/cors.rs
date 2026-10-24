//! Strict CORS for the browser client, driven by the same exact-origin
//! allow-list the auth guard enforces. Runs outermost so preflights are
//! answered without a bearer token, while every real request still passes
//! the guard. Bearer tokens travel in `Authorization`; no cookies are used,
//! so `Access-Control-Allow-Credentials` is never sent and the origin is
//! always echoed exactly, never `*`.

use axum::extract::{Request, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};

use super::{AppState, error_body};

/// Request headers a browser may send; anything else fails preflight.
const ALLOWED_HEADERS: [&str; 2] = ["authorization", "content-type"];
const PREFLIGHT_MAX_AGE_SECS: &str = "600";
const PREFLIGHT_VARY: &str =
    "Origin, Access-Control-Request-Method, Access-Control-Request-Headers";

pub async fn cors(State(state): State<AppState>, request: Request, next: Next) -> Response {
    let Some(origin) = request.headers().get(header::ORIGIN).cloned() else {
        // Non-browser client. The response still depends on Origin for
        // caches, so say so.
        let mut response = next.run(request).await;
        vary(&mut response, "Origin");
        return response;
    };
    let allowed = origin
        .to_str()
        .is_ok_and(|o| state.allowed_origins.iter().any(|a| a == o));
    if !allowed {
        // No Access-Control-Allow-Origin: the browser hides the response,
        // and nothing reaches the store.
        return rejected("origin_rejected", "origin is not allowed", "Origin");
    }
    let is_preflight = request.method() == Method::OPTIONS
        && request
            .headers()
            .contains_key(header::ACCESS_CONTROL_REQUEST_METHOD);
    if is_preflight {
        return preflight(request.uri().path(), request.headers(), origin);
    }
    let mut response = next.run(request).await;
    // Success and error responses alike (401/404/405/409/413/503) must be
    // readable by the allowed page, so it can show the real outcome.
    response
        .headers_mut()
        .insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    vary(&mut response, "Origin");
    response
}

fn preflight(path: &str, headers: &HeaderMap, origin: HeaderValue) -> Response {
    let Some(method) = route_method(path) else {
        return rejected("cors_rejected", "no such API route", PREFLIGHT_VARY);
    };
    let requested = headers
        .get(header::ACCESS_CONTROL_REQUEST_METHOD)
        .and_then(|v| v.to_str().ok());
    if requested != Some(method) {
        return rejected(
            "cors_rejected",
            "method not allowed for this route",
            PREFLIGHT_VARY,
        );
    }
    if !requested_headers_allowed(headers) {
        return rejected(
            "cors_rejected",
            "request header not allowed",
            PREFLIGHT_VARY,
        );
    }
    let mut response = StatusCode::NO_CONTENT.into_response();
    let h = response.headers_mut();
    h.insert(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    h.insert(
        header::ACCESS_CONTROL_ALLOW_METHODS,
        HeaderValue::from_static(method),
    );
    h.insert(
        header::ACCESS_CONTROL_ALLOW_HEADERS,
        HeaderValue::from_static("authorization, content-type"),
    );
    h.insert(
        header::ACCESS_CONTROL_MAX_AGE,
        HeaderValue::from_static(PREFLIGHT_MAX_AGE_SECS),
    );
    vary(&mut response, PREFLIGHT_VARY);
    response
}

/// The single method each API path accepts. Must stay in step with
/// `router`; the CORS tests pin both.
fn route_method(path: &str) -> Option<&'static str> {
    let segments: Vec<&str> = path.split('/').collect();
    match segments.as_slice() {
        ["", "v1", "conversations", id, "commands"] if !id.is_empty() => Some("POST"),
        ["", "v1", "conversations", id, "queue"] if !id.is_empty() => Some("GET"),
        ["", "v1", "commands", id] if !id.is_empty() => Some("GET"),
        ["", "v1", "environment"] => Some("GET"),
        _ => None,
    }
}

fn requested_headers_allowed(headers: &HeaderMap) -> bool {
    headers
        .get_all(header::ACCESS_CONTROL_REQUEST_HEADERS)
        .iter()
        .all(|value| {
            value.to_str().is_ok_and(|list| {
                list.split(',')
                    .map(str::trim)
                    .filter(|h| !h.is_empty())
                    .all(|h| ALLOWED_HEADERS.iter().any(|a| a.eq_ignore_ascii_case(h)))
            })
        })
}

fn rejected(code: &str, message: &str, vary_on: &'static str) -> Response {
    let mut response = error_body(StatusCode::FORBIDDEN, code, message).into_response();
    vary(&mut response, vary_on);
    response
}

fn vary(response: &mut Response, value: &'static str) {
    response
        .headers_mut()
        .append(header::VARY, HeaderValue::from_static(value));
}
