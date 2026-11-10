use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::OnceLock;

use axum::Router;
use axum::http::HeaderValue;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, MutexGuard, oneshot, watch};

use crate::tailnet::serve_config::{loopback_addr, needs_loopback};

/* what the loopback router serves besides the API */
pub struct Site {
    pub web_dir: Option<PathBuf>,
    pub origins: Vec<HeaderValue>,
}

/* dropping the sender closes the loopback listener */
pub type Slot<'a> = MutexGuard<'a, Option<oneshot::Sender<()>>>;

#[derive(Default)]
pub struct Listening {
    /* set once the main listener is bound */
    pub addr: OnceLock<SocketAddr>,
    pub site: OnceLock<Site>,
    loopback: Mutex<Option<oneshot::Sender<()>>>,
}

impl Listening {
    /* held across a whole on, off or read */
    pub async fn slot(&self) -> Slot<'_> {
        self.loopback.lock().await
    }
}

/* Ok(true): this call opened it */
pub async fn open(
    slot: &mut Slot<'_>,
    listen: SocketAddr,
    router: impl FnOnce() -> Router,
    shutdown: watch::Receiver<bool>,
) -> Result<bool, String> {
    if slot.is_some() || !needs_loopback(listen) {
        return Ok(false);
    }

    let addr = loopback_addr(listen);
    let listener = TcpListener::bind(addr)
        .await
        .map_err(|error| bind_refusal(addr, &error))?;
    let (stop, stopped) = oneshot::channel();

    tokio::spawn(serve(listener, router(), stopped, shutdown));
    tracing::info!(%addr, "tailscale https loopback listener open");
    **slot = Some(stop);

    Ok(true)
}

pub fn close(slot: &mut Slot<'_>) {
    if slot.take().is_some() {
        tracing::info!("tailscale https loopback listener closed");
    }
}

fn bind_refusal(addr: SocketAddr, error: &std::io::Error) -> String {
    tracing::warn!(%addr, %error, "tailscale https loopback bind failed");

    format!(
        "Markhor could not open {addr} for Tailscale HTTPS ({error}). Free that port, then try again."
    )
}

/* no ConnectInfo: handlers cannot see the peer */
async fn serve(
    listener: TcpListener,
    router: Router,
    stopped: oneshot::Receiver<()>,
    mut shutdown: watch::Receiver<bool>,
) {
    let signal = async move {
        tokio::select! {
            _ = stopped => {}
            _ = shutdown.wait_for(|stop| *stop) => {}
        }
    };

    if let Err(error) = axum::serve(listener, router)
        .with_graceful_shutdown(signal)
        .await
    {
        tracing::warn!(%error, "tailscale https loopback listener failed");
    }
}
