//! Minimal authenticated HTTP boundary over the store. Binds loopback only;
//! public exposure needs a later reviewed TLS/device-enrolment design.

mod auth;
mod cors;
mod handlers;

use std::future::Future;
use std::net::SocketAddr;
use std::sync::Arc;

use axum::Json;
use axum::Router;
use axum::extract::DefaultBodyLimit;
use axum::http::StatusCode;
use axum::middleware::from_fn_with_state;
use axum::routing::{get, post};
use tokio::net::TcpListener;

pub use auth::{Auth, MIN_TOKEN_BYTES, Principal};

use crate::store::Store;

pub const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Clone)]
pub struct AppState {
    pub store: Store,
    pub auth: Arc<Auth>,
    pub allowed_origins: Arc<Vec<String>>,
}

impl AppState {
    pub fn new(store: Store, auth: Auth, allowed_origins: Vec<String>) -> Self {
        Self {
            store,
            auth: Arc::new(auth),
            allowed_origins: Arc::new(allowed_origins),
        }
    }
}

pub fn router(state: AppState) -> Router {
    Router::new()
        .route("/v1/conversations/{id}/commands", post(handlers::submit))
        .route("/v1/conversations/{id}/queue", get(handlers::queue))
        .route("/v1/commands/{id}", get(handlers::command))
        .route("/v1/environment", get(handlers::environment))
        // Explicit fallback so unknown paths pass through the same guard and
        // CORS layers (axum only layers routes and fallbacks added before).
        .fallback(handlers::not_found)
        .layer(from_fn_with_state(state.clone(), auth::guard))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(from_fn_with_state(state.clone(), cors::cors))
        .with_state(state)
}

/// Refuses any non-loopback address: this build has no TLS or device
/// enrolment, so it must not be reachable from the network.
pub async fn bind_loopback(addr: SocketAddr) -> std::io::Result<TcpListener> {
    if !addr.ip().is_loopback() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::PermissionDenied,
            format!("{addr} is not a loopback address"),
        ));
    }
    TcpListener::bind(addr).await
}

pub async fn serve(
    listener: TcpListener,
    state: AppState,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> std::io::Result<()> {
    axum::serve(listener, router(state))
        .with_graceful_shutdown(shutdown)
        .await
}

pub(crate) fn error_body(
    status: StatusCode,
    code: &str,
    message: &str,
) -> (StatusCode, Json<serde_json::Value>) {
    (
        status,
        Json(serde_json::json!({ "error": code, "message": message, "acknowledged": false })),
    )
}
