use std::net::SocketAddr;
use std::sync::Arc;

use axum::Router;

use crate::server_app::App;
use crate::tailnet::cli::Tailscale;
use crate::tailnet::serve_config::needs_loopback;
use crate::tailnet::switch::{Serving, settle};

pub fn tailscale() -> Option<Tailscale> {
    Tailscale::find(std::env::var_os("PATH").as_deref())
}

pub fn serving<'a>(app: &App, tailscale: Option<&'a Tailscale>, listen: SocketAddr) -> Serving<'a> {
    Serving {
        tailscale,
        listen,
        shutdown: app.shutdown.clone(),
    }
}

/* the same router as the main listener */
pub fn loopback_router(app: &Arc<App>) -> Router {
    let site = app.listening.site.get();
    let web_dir = site.and_then(|site| site.web_dir.as_deref());
    let origins = site.map_or(&[][..], |site| &site.origins);

    crate::http::router::build_router(app.clone(), web_dir, origins)
}

/* Tailscale keeps Serve across restarts; reopen to match */
pub fn restore_at_boot(app: &Arc<App>, listen: SocketAddr) {
    if !needs_loopback(listen) {
        return;
    }

    let Some(tailscale) = tailscale() else {
        return;
    };
    let app = app.clone();

    tokio::spawn(async move {
        let mut slot = app.listening.slot().await;
        let state = settle(&mut slot, serving(&app, Some(&tailscale), listen), || {
            loopback_router(&app)
        })
        .await;

        tracing::info!(phase = ?state.phase, "tailscale https checked at start");
    });
}
