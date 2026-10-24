use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::http::HeaderValue;
use tokio::net::TcpListener;
use tokio::sync::{Notify, watch};
use tokio::task::JoinHandle;
use zenro_adapter_fake::Barriers;

use crate::access::rate_limit::RateLimiter;
use crate::access::token::load_or_create_token;
use crate::adapter_select::Adapters;
use crate::command::submit::SubmitContext;
use crate::dispatch::active_runs::ActiveRuns;
use crate::dispatch::scheduler::{Dispatcher, run_scheduler};
use crate::http::router::build_router;
use crate::op_error::OpError;
use crate::project::paths::WorkspaceRoots;
use crate::run::boot::recover_at_boot;
use crate::run::reconcile::{Reconciler, reconcile_all};
use crate::server_app::App;
use crate::store::handle::Store;
use crate::store::lock::{DataDirLock, lock_data_dir};
use crate::store::open::DATABASE_FILE;
use crate::worktree::reconcile::reconcile_at_boot;

const RUN_DRAIN_TIMEOUT: Duration = Duration::from_secs(10);
const HTTP_DRAIN_TIMEOUT: Duration = Duration::from_secs(5);

pub struct ServerConfig {
    pub bind: SocketAddr,
    pub data_dir: PathBuf,
    pub web_dir: Option<PathBuf>,
    pub dev_origins: Vec<HeaderValue>,
    pub adapters: Adapters,
    pub barriers: Arc<Barriers>,
    pub reconcile_timeout: Duration,
    pub home: PathBuf,
    pub projects_root: Option<PathBuf>,
}

#[derive(Debug, thiserror::Error)]
pub enum StartError {
    #[error("data dir: {0}")]
    DataDir(String),
    #[error("{0}")]
    Locked(String),
    #[error("token: {0}")]
    Token(String),
    #[error("workspace: {0}")]
    Workspace(String),
    #[error("store: {0}")]
    Store(#[from] OpError),
    #[error("bind {addr}: {error}")]
    Bind {
        addr: SocketAddr,
        error: std::io::Error,
    },
}

pub struct RunningServer {
    pub addr: SocketAddr,
    token: String,
    shutdown: watch::Sender<bool>,
    active_runs: Arc<ActiveRuns>,
    serve: JoinHandle<std::io::Result<()>>,
    scheduler: JoinHandle<()>,
    reconcile: JoinHandle<()>,
    worktrees: JoinHandle<()>,
    _lock: DataDirLock,
}

pub async fn start_server(mut config: ServerConfig) -> Result<RunningServer, StartError> {
    config.data_dir = std::fs::create_dir_all(&config.data_dir)
        .and_then(|()| std::fs::canonicalize(&config.data_dir))
        .map_err(|error| StartError::DataDir(format!("{}: {error}", config.data_dir.display())))?;

    let roots = WorkspaceRoots::resolve(&config.home, config.projects_root.as_deref())
        .map_err(StartError::Workspace)?;
    let lock = lock_data_dir(&config.data_dir).map_err(StartError::Locked)?;
    let token = load_or_create_token(&config.data_dir).map_err(StartError::Token)?;
    let store = Store::open(&config.data_dir.join(DATABASE_FILE)).await?;
    let adapters = Arc::new(config.adapters);
    let boot = recover_at_boot(&store, &adapters).await?;
    let scheduler = Arc::new(Notify::new());
    let active_runs = Arc::new(ActiveRuns::default());
    let (shutdown, shutdown_rx) = watch::channel(false);
    let revealed = token.reveal().to_owned();
    let app = Arc::new(App {
        store: store.clone(),
        data_dir: config.data_dir.clone(),
        submit: SubmitContext {
            store: store.clone(),
            adapters: adapters.clone(),
            scheduler: scheduler.clone(),
            active_runs: active_runs.clone(),
        },
        scheduler: scheduler.clone(),
        token,
        limiter: RateLimiter::new(),
        shutdown: shutdown_rx.clone(),
        roots,
        barriers: config.barriers.clone(),
    });
    let router = build_router(app, config.web_dir.as_deref(), &config.dev_origins);
    let listener = TcpListener::bind(config.bind)
        .await
        .map_err(|error| StartError::Bind {
            addr: config.bind,
            error,
        })?;
    let addr = listener.local_addr().map_err(|error| StartError::Bind {
        addr: config.bind,
        error,
    })?;

    let mut http_shutdown = shutdown_rx.clone();
    let serve = tokio::spawn(async move {
        axum::serve(listener, router)
            .with_graceful_shutdown(async move {
                let _ = http_shutdown.wait_for(|stop| *stop).await;
            })
            .await
    });
    let reconciler = Reconciler {
        store: store.clone(),
        recovering: boot.recovering.clone(),
        scheduler: scheduler.clone(),
        timeout: config.reconcile_timeout,
    };
    let reconcile_task = tokio::spawn(reconcile_all(reconciler, boot.asked));
    let worktrees_task = tokio::spawn(reconcile_at_boot(store.clone(), config.barriers.clone()));
    let dispatcher = Arc::new(Dispatcher {
        store,
        adapters,
        active_runs: active_runs.clone(),
        scheduler: scheduler.clone(),
        barriers: config.barriers,
        recovering: boot.recovering,
    });
    let scheduler_task = tokio::spawn(run_scheduler(dispatcher, shutdown_rx));

    scheduler.notify_one();
    tracing::info!(%addr, recovered = boot.recovered, "zenro serving");

    Ok(RunningServer {
        addr,
        token: revealed,
        shutdown,
        active_runs,
        serve,
        scheduler: scheduler_task,
        reconcile: reconcile_task,
        worktrees: worktrees_task,
        _lock: lock,
    })
}

impl RunningServer {
    pub fn token(&self) -> &str {
        &self.token
    }

    pub fn open_url(&self) -> String {
        format!("http://{}/#token={}", self.addr, self.token)
    }

    pub async fn shutdown(self) {
        self.shutdown.send_replace(true);

        let interrupted = self.active_runs.interrupt_all();

        tracing::info!(interrupted, "shutting down");

        let drained = tokio::time::timeout(RUN_DRAIN_TIMEOUT, async {
            while self.active_runs.count() > 0 {
                tokio::time::sleep(Duration::from_millis(20)).await;
            }
        })
        .await;

        if drained.is_err() {
            tracing::warn!(
                left = self.active_runs.count(),
                "runs still active at shutdown; boot recovery will mark them"
            );
        }

        if tokio::time::timeout(HTTP_DRAIN_TIMEOUT, self.serve)
            .await
            .is_err()
        {
            tracing::warn!("http connections did not drain in time");
        }

        self.scheduler.abort();
        self.reconcile.abort();
        self.worktrees.abort();
    }
}
