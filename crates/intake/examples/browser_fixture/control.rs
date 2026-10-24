//! Control page on its own loopback port: arm one-shot fault modes, trigger a
//! concurrent phone send, and read the request log. Mutations require the
//! page's own origin (or none) plus a custom header. Other origins would
//! need a preflight, which this router never grants.

use std::sync::Arc;

use axum::extract::State;
use axum::http::{HeaderMap, StatusCode, header};
use axum::response::{Html, IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use serde::Deserialize;
use serde_json::json;

use crate::faults::{Faults, Mode};

#[derive(Clone)]
struct Control {
    faults: Arc<Faults>,
    app: Router,
    data_dir: String,
    environment: String,
}

#[derive(Deserialize)]
struct Arm {
    mode: Mode,
}

#[derive(Deserialize)]
struct Link {
    down: bool,
}

pub fn router(faults: Arc<Faults>, app: Router, data_dir: String, environment: String) -> Router {
    Router::new()
        .route("/", get(page))
        .route("/state", get(state))
        .route("/arm", post(arm))
        .route("/link", post(link))
        .route("/phone-send", post(phone_send))
        .with_state(Control {
            faults,
            app,
            data_dir,
            environment,
        })
}

fn trusted(headers: &HeaderMap) -> bool {
    let origin_ok = headers
        .get(header::ORIGIN)
        .is_none_or(|origin| origin.as_bytes() == crate::CONTROL_ORIGIN.as_bytes());
    origin_ok && headers.contains_key("x-fixture-control")
}

fn forbidden() -> Response {
    (
        StatusCode::FORBIDDEN,
        "control requests must come from the control page",
    )
        .into_response()
}

async fn page() -> Html<&'static str> {
    Html(include_str!("control.html"))
}

async fn state(State(control): State<Control>) -> Json<serde_json::Value> {
    let (armed, log) = control.faults.snapshot();
    Json(json!({
        "armed": armed,
        "link_down": control.faults.link_down(),
        "environment_id": control.environment,
        "log": log,
        "data_dir": control.data_dir,
        "conversation": crate::CONVERSATION,
        "ui_origin": crate::UI_ORIGIN,
    }))
}

async fn arm(
    State(control): State<Control>,
    headers: HeaderMap,
    Json(request): Json<Arm>,
) -> Response {
    if !trusted(&headers) {
        return forbidden();
    }
    control.faults.arm(request.mode);
    Json(json!({ "armed": control.faults.armed() })).into_response()
}

/// Simulated proxy disconnection (all requests through :7411), not real
/// device or OS networking.
async fn link(
    State(control): State<Control>,
    headers: HeaderMap,
    Json(request): Json<Link>,
) -> Response {
    if !trusted(&headers) {
        return forbidden();
    }
    control.faults.set_link_down(request.down);
    Json(json!({ "link_down": control.faults.link_down() })).into_response()
}

async fn phone_send(State(control): State<Control>, headers: HeaderMap) -> Response {
    if !trusted(&headers) {
        return forbidden();
    }
    let path = format!("/v1/conversations/{}/commands", crate::CONVERSATION);
    let note = crate::proxy::phone_send(control.app.clone(), path).await;
    Json(json!({ "note": note })).into_response()
}
