use std::net::SocketAddr;

use tokio::net::TcpListener;

use crate::server_start_error::StartError;

pub async fn bind_listener(bind: SocketAddr) -> Result<(TcpListener, SocketAddr), StartError> {
    let fail = |error: std::io::Error| StartError::Bind { addr: bind, error };
    let listener = TcpListener::bind(bind).await.map_err(fail)?;
    let addr = listener.local_addr().map_err(fail)?;

    Ok((listener, addr))
}
