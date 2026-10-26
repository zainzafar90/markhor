use std::net::SocketAddr;

use axum::Router;
use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::server_start_error::StartError;

pub async fn bind_listener(bind: SocketAddr) -> Result<(TcpListener, SocketAddr), StartError> {
    let fail = |error: std::io::Error| StartError::Bind { addr: bind, error };
    let listener = TcpListener::bind(bind).await.map_err(fail)?;
    let addr = listener.local_addr().map_err(fail)?;

    Ok((listener, addr))
}

/* ends when the shutdown signal flips */
pub fn serve_http(
    listener: TcpListener,
    router: Router,
    mut shutdown: watch::Receiver<bool>,
) -> JoinHandle<std::io::Result<()>> {
    tokio::spawn(async move {
        axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                let _ = shutdown.wait_for(|stop| *stop).await;
            })
            .await
    })
}
