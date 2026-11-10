use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use markhor_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::server_app::App;
use crate::tailnet::app::{loopback_router, serving, tailscale};
use crate::tailnet::state::TailnetHttps;
use crate::tailnet::switch::{settle, switch_off, switch_on};

pub fn tailnet_router() -> Router<Arc<App>> {
    Router::new()
        .route("/tailnet/https", get(get_https))
        .route("/tailnet/https/on", post(post_on))
        .route("/tailnet/https/off", post(post_off))
}

/* the CLI changes machine-wide state: owners only */
fn owner_listen(app: &App, asker: &DeviceOwner) -> Result<SocketAddr, ApiError> {
    if !asker.is_owner {
        tracing::warn!(by = asker.label(), "tailscale refused: not an owner");

        return Err(ApiError::new(
            Some(app.environment_id()),
            ErrorCode::OwnerOnly,
            "only an owner device may manage Tailscale HTTPS",
        ));
    }

    app.listening.addr.get().copied().ok_or_else(|| {
        ApiError::new(
            Some(app.environment_id()),
            ErrorCode::Unsupported,
            "the server address is not known yet; try again",
        )
    })
}

fn changed(
    app: &App,
    result: Result<TailnetHttps, String>,
) -> Result<Json<TailnetHttps>, ApiError> {
    result.map(Json).map_err(|message| {
        ApiError::new(Some(app.environment_id()), ErrorCode::Unsupported, message)
    })
}

async fn get_https(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
) -> Result<Json<TailnetHttps>, ApiError> {
    let listen = owner_listen(&app, &asker)?;
    let tailscale = tailscale();
    let mut slot = app.listening.slot().await;
    let state = settle(&mut slot, serving(&app, tailscale.as_ref(), listen), || {
        loopback_router(&app)
    })
    .await;

    Ok(Json(state))
}

async fn post_on(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
) -> Result<Json<TailnetHttps>, ApiError> {
    let listen = owner_listen(&app, &asker)?;
    let tailscale = tailscale();
    let mut slot = app.listening.slot().await;
    let result = switch_on(&mut slot, serving(&app, tailscale.as_ref(), listen), || {
        loopback_router(&app)
    })
    .await;

    tracing::info!(
        by = asker.label(),
        ok = result.is_ok(),
        "tailscale https on"
    );

    changed(&app, result)
}

async fn post_off(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
) -> Result<Json<TailnetHttps>, ApiError> {
    let listen = owner_listen(&app, &asker)?;
    let tailscale = tailscale();
    let mut slot = app.listening.slot().await;
    let result = switch_off(&mut slot, serving(&app, tailscale.as_ref(), listen)).await;

    tracing::info!(
        by = asker.label(),
        ok = result.is_ok(),
        "tailscale https off"
    );

    changed(&app, result)
}
