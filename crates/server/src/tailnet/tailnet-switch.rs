use std::net::SocketAddr;

use axum::Router;
use tokio::sync::watch;

use crate::tailnet::cli::Tailscale;
use crate::tailnet::loopback::{Slot, close, open};
use crate::tailnet::service;
use crate::tailnet::state::{Phase, TailnetHttps};

pub struct Serving<'a> {
    pub tailscale: Option<&'a Tailscale>,
    pub listen: SocketAddr,
    pub shutdown: watch::Receiver<bool>,
}

/* listener first, so Serve never fronts nothing */
pub async fn switch_on(
    slot: &mut Slot<'_>,
    serving: Serving<'_>,
    router: impl FnOnce() -> Router,
) -> Result<TailnetHttps, String> {
    let opened = open(slot, serving.listen, router, serving.shutdown.clone()).await?;
    let result = service::turn_on(serving.tailscale, serving.listen).await;

    if opened && result.is_err() {
        close_unless_fronted(slot, &serving).await;
    }

    result
}

/* errors can follow accepted Serve; unreadable stays open */
async fn close_unless_fronted(slot: &mut Slot<'_>, serving: &Serving<'_>) {
    let state = service::read(serving.tailscale, serving.listen).await;

    if !matches!(state.phase, Phase::On | Phase::Unavailable) {
        close(slot).await;
    }
}

/* on failure Serve may still front the listener */
pub async fn switch_off(slot: &mut Slot<'_>, serving: Serving<'_>) -> Result<TailnetHttps, String> {
    let result = service::turn_off(serving.tailscale, serving.listen).await;

    if result.is_ok() {
        close(slot).await;
    }

    result
}

/* unknown phases leave the listener as is */
pub async fn settle(
    slot: &mut Slot<'_>,
    serving: Serving<'_>,
    router: impl FnOnce() -> Router,
) -> TailnetHttps {
    let state = service::read(serving.tailscale, serving.listen).await;

    match state.phase {
        Phase::On => match open(slot, serving.listen, router, serving.shutdown).await {
            Ok(_) => state,
            Err(message) => TailnetHttps::unavailable(message),
        },
        Phase::Off | Phase::PortTaken | Phase::NotInstalled => {
            close(slot).await;

            state
        }
        _ => state,
    }
}
