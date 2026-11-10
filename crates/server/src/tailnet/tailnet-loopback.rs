use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::OnceLock;

use axum::Router;
use axum::http::HeaderValue;
use tokio::net::TcpListener;
use tokio::sync::{Mutex, MutexGuard, oneshot, watch};

use crate::tailnet::fd_gate;
use crate::tailnet::serve_config::{loopback_addr, needs_loopback};

/* what the loopback router serves besides the API */
pub struct Site {
    pub web_dir: Option<PathBuf>,
    pub origins: Vec<HeaderValue>,
}

/* released resolves once the socket drops */
pub struct Open {
    stop: oneshot::Sender<()>,
    released: oneshot::Receiver<()>,
}

pub type Slot<'a> = MutexGuard<'a, Option<Open>>;

/* dropping it wakes the closer */
struct Guarded {
    inner: TcpListener,
    _released: oneshot::Sender<()>,
}

impl axum::serve::Listener for Guarded {
    type Io = <TcpListener as axum::serve::Listener>::Io;
    type Addr = SocketAddr;

    async fn accept(&mut self) -> (Self::Io, Self::Addr) {
        axum::serve::Listener::accept(&mut self.inner).await
    }

    fn local_addr(&self) -> std::io::Result<Self::Addr> {
        self.inner.local_addr()
    }
}

#[derive(Default)]
pub struct Listening {
    /* set once the main listener is bound */
    pub addr: OnceLock<SocketAddr>,
    pub site: OnceLock<Site>,
    loopback: Mutex<Option<Open>>,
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
    let listener = fd_gate::bind(addr).map_err(|error| bind_refusal(addr, &error))?;
    let (stop, stopped) = oneshot::channel();
    let (_released, released) = oneshot::channel();
    let listener = Guarded {
        inner: listener,
        _released,
    };

    tokio::spawn(serve(listener, router(), stopped, shutdown));
    tracing::info!(%addr, "tailscale https loopback listener open");
    **slot = Some(Open { stop, released });

    Ok(true)
}

/* waits for socket drop, not open streams */
pub async fn close(slot: &mut Slot<'_>) {
    let Some(Open { stop, released }) = slot.take() else {
        return;
    };

    drop(stop);
    drop(released.await);
    tracing::info!("tailscale https loopback listener closed");
}

fn bind_refusal(addr: SocketAddr, error: &std::io::Error) -> String {
    tracing::warn!(%addr, %error, "tailscale https loopback bind failed");

    format!(
        "Markhor could not open {addr} for Tailscale HTTPS ({error}). Free that port, then try again."
    )
}

/* no ConnectInfo: handlers cannot see the peer */
async fn serve(
    listener: Guarded,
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
