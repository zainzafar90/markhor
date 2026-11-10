use std::net::SocketAddr;
use std::sync::Arc;

use axum::extract::State;
use axum::routing::{get, post};
use axum::{Extension, Json, Router};
use markhor_contract::reply::ErrorCode;

use crate::access::auth::DeviceOwner;
use crate::http::error::ApiError;
use crate::server_app::App;
use crate::tailnet::cli::Tailscale;
use crate::tailnet::service;
use crate::tailnet::state::TailnetHttps;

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

    app.listen_addr.get().copied().ok_or_else(|| {
        ApiError::new(
            Some(app.environment_id()),
            ErrorCode::Unsupported,
            "the server address is not known yet; try again",
        )
    })
}

fn tailscale() -> Option<Tailscale> {
    Tailscale::find(std::env::var_os("PATH").as_deref())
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

    Ok(Json(service::read(tailscale().as_ref(), listen).await))
}

async fn post_on(
    State(app): State<Arc<App>>,
    Extension(asker): Extension<DeviceOwner>,
) -> Result<Json<TailnetHttps>, ApiError> {
    let listen = owner_listen(&app, &asker)?;
    let result = service::turn_on(tailscale().as_ref(), listen).await;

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
    let result = service::turn_off(tailscale().as_ref(), listen).await;

    tracing::info!(
        by = asker.label(),
        ok = result.is_ok(),
        "tailscale https off"
    );

    changed(&app, result)
}
