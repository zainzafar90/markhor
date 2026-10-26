use std::io::ErrorKind;
use std::sync::Arc;

use axum::body::Body;
use hyper::Response;
use hyper_util::rt::TokioIo;
use tokio::net::TcpStream;

use crate::preview::gateway_body::Limited;
use crate::preview::gateway_pages as pages;
use crate::preview::slot::SlotShared;

pub type Upstream = (
    hyper::client::conn::http1::SendRequest<Limited>,
    tokio::task::JoinHandle<()>,
);

/* the one dial: the slot's own upstream, whatever the request says */
pub async fn connect(shared: &Arc<SlotShared>) -> Result<Upstream, Response<Body>> {
    let dial = TcpStream::connect(shared.upstream);
    let stream = match tokio::time::timeout(shared.limits.connect, dial).await {
        Err(_) => return Err(pages::slow()),
        Ok(Err(error)) if error.kind() == ErrorKind::ConnectionRefused => {
            shared.mark_stopped();
            tracing::info!(
                slot = shared.index,
                port = shared.gateway_port,
                "preview upstream refused"
            );

            return Err(pages::stopped());
        }
        Ok(Err(error)) => {
            tracing::warn!(slot = shared.index, %error, "cannot reach the preview upstream");

            return Err(pages::unavailable());
        }
        Ok(Ok(stream)) => stream,
    };
    let (sender, connection) = hyper::client::conn::http1::handshake(TokioIo::new(stream))
        .await
        .map_err(|error| {
            tracing::warn!(slot = shared.index, %error, "preview upstream handshake failed");

            pages::unavailable()
        })?;
    let index = shared.index;
    let task = tokio::spawn(async move {
        if let Err(error) = connection.with_upgrades().await {
            tracing::debug!(slot = index, %error, "preview upstream connection ended");
        }
    });

    Ok((sender, task))
}
