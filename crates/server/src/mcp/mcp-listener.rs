use std::net::{Ipv4Addr, SocketAddr};
use std::sync::Arc;

use tokio::net::TcpListener;
use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::mcp::http::mcp_router;
use crate::server_app::App;
use crate::server_start_error::StartError;

/* loopback only, whatever the device API binds; port 0 picks a free one */
const MCP_BIND: SocketAddr = SocketAddr::new(std::net::IpAddr::V4(Ipv4Addr::LOCALHOST), 0);

pub struct McpListener {
    pub serve: JoinHandle<std::io::Result<()>>,
}

/* sessions are minted only after this binds */
pub async fn start_listener(
    app: Arc<App>,
    mut shutdown: watch::Receiver<bool>,
) -> Result<McpListener, StartError> {
    let fail = |error: std::io::Error| StartError::Bind {
        addr: MCP_BIND,
        error,
    };
    let listener = TcpListener::bind(MCP_BIND).await.map_err(fail)?;
    let address = listener.local_addr().map_err(fail)?;

    app.mcp.open(address);
    tracing::info!(%address, "agent tools listener ready");

    let router = mcp_router(app);
    let serve = tokio::spawn(async move {
        axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                let _ = shutdown.wait_for(|stop| *stop).await;
            })
            .await
    });

    Ok(McpListener { serve })
}
