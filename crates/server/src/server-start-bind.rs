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

pub struct Listeners {
    pub addr: SocketAddr,
    pub http: JoinHandle<std::io::Result<()>>,
    pub agent_tools: crate::mcp::listener::McpListener,
}

pub struct ListenSettings {
    bind: SocketAddr,
    web_dir: Option<std::path::PathBuf>,
    origins: Vec<axum::http::HeaderValue>,
}

impl From<&crate::server_start_types::ServerConfig> for ListenSettings {
    fn from(config: &crate::server_start_types::ServerConfig) -> Self {
        Self {
            bind: config.bind,
            web_dir: config.web_dir.clone(),
            origins: config.dev_origins.clone(),
        }
    }
}

pub async fn listen(
    app: std::sync::Arc<crate::server_app::App>,
    config: ListenSettings,
    shutdown: watch::Receiver<bool>,
) -> Result<Listeners, StartError> {
    let router =
        crate::http::router::build_router(app.clone(), config.web_dir.as_deref(), &config.origins);
    let (listener, addr) = bind_listener(config.bind).await?;

    app.previews.set_server_port(addr.port());

    if app.listening.addr.set(addr).is_err() {
        tracing::warn!("listener address was already set");
    }

    let site = crate::tailnet::loopback::Site {
        web_dir: config.web_dir,
        origins: config.origins,
    };

    if app.listening.site.set(site).is_err() {
        tracing::warn!("listener site was already set");
    }

    crate::tailnet::app::restore_at_boot(&app, addr);

    let agent_tools = crate::mcp::listener::start_listener(app, shutdown.clone()).await?;
    let http = serve_http(listener, router, shutdown);

    Ok(Listeners {
        addr,
        http,
        agent_tools,
    })
}
