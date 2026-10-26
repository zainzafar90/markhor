use std::net::SocketAddr;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Duration;

use axum::http::HeaderValue;
use tokio::sync::{Notify, watch};
use tokio::task::JoinHandle;
use zenro_adapter_fake::Barriers;

use crate::access::rate_limit::RateLimiter;
use crate::access::token::load_or_create_token;
use crate::adapter_select::Adapters;
use crate::attachment::files::AttachmentDir;
use crate::attachment::sweep::sweep_attachments;
use crate::attachment::upload::Uploads;
use crate::checkpoint::Checkpoints;
use crate::command::submit::SubmitContext;
use crate::composer::catalog::CommandCatalog;
use crate::dispatch::active_runs::ActiveRuns;
use crate::dispatch::folder_locks::FolderLocks;
use crate::dispatch::scheduler::{Dispatcher, run_scheduler};
use crate::files::cache::FileCache;
use crate::files::edits_switch::FileEdits;
use crate::http::router::build_router;
use crate::notes::listen::listen_notes;
use crate::peer::client::PeerClient;
use crate::project::paths::WorkspaceRoots;
use crate::project_search::index_store::IndexStore;
use crate::push::{hub::PushHub, watch::watch_events};
use crate::rewind::Rewinds;
use crate::run::{boot::recover_at_boot, reconcile::Reconciler, reconcile::reconcile_all};
use crate::scripts::runner::ScriptRunner;
use crate::server_app::App;
use crate::server_start_bind::bind_listener;
pub use crate::server_start_error::StartError;
use crate::store::{handle::Store, lock::DataDirLock, lock::lock_data_dir, open::DATABASE_FILE};
use crate::warm::{chats::WarmChats, reaper::reap_warm_chats};
use crate::worktree::reconcile::reconcile_at_boot;

pub struct ServerConfig {
    pub bind: SocketAddr,
    pub data_dir: PathBuf,
    pub web_dir: Option<PathBuf>,
    pub dev_origins: Vec<HeaderValue>,
    pub adapters: Adapters,
    pub barriers: Arc<Barriers>,
    pub reconcile_timeout: Duration,
    pub roots: WorkspaceRoots,
}

pub struct RunningServer {
    pub addr: SocketAddr,
    pub(crate) token: String,
    pub(crate) shutdown: watch::Sender<bool>,
    pub(crate) active_runs: Arc<ActiveRuns>,
    pub(crate) serve: JoinHandle<std::io::Result<()>>,
    pub(crate) scheduler: JoinHandle<()>,
    pub(crate) reconcile: JoinHandle<()>,
    pub(crate) worktrees: JoinHandle<()>,
    pub(crate) warm: Arc<WarmChats>,
    pub(crate) reaper: JoinHandle<()>,
    pub(crate) scripts: ScriptRunner,
    pub(crate) _lock: DataDirLock,
}

pub async fn start_server(mut config: ServerConfig) -> Result<RunningServer, StartError> {
    config.data_dir = std::fs::create_dir_all(&config.data_dir)
        .and_then(|()| std::fs::canonicalize(&config.data_dir))
        .map_err(|error| StartError::DataDir(format!("{}: {error}", config.data_dir.display())))?;

    let lock = lock_data_dir(&config.data_dir).map_err(StartError::Locked)?;
    let token = load_or_create_token(&config.data_dir).map_err(StartError::Token)?;
    let attachments = AttachmentDir::open(&config.data_dir)
        .map_err(|error| StartError::DataDir(format!("attachments: {error}")))?;
    let store = Store::open(&config.data_dir.join(DATABASE_FILE)).await?;
    let scheduler = Arc::new(Notify::new());
    let folder_locks = FolderLocks::new(scheduler.clone());
    let checkpoints = Checkpoints::open(&config.data_dir, store.clone(), folder_locks.clone())
        .map_err(|error| StartError::DataDir(format!("checkpoints: {error}")))?;
    let recovered = checkpoints.recover(&config.barriers).await?;

    config.adapters.attach_store(store.clone())?;

    let adapters = Arc::new(config.adapters);
    let boot = recover_at_boot(&store, &adapters).await?;

    listen_notes(&store, &adapters);

    let warm = WarmChats::load(store.clone(), adapters.clone()).await?;
    let push = PushHub::open(&config.data_dir, store.clone())
        .await
        .map_err(StartError::Push)?;
    let active_runs = Arc::new(ActiveRuns::default());
    let (shutdown, shutdown_rx) = watch::channel(false);
    let revealed = token.reveal().to_owned();
    let scripts = ScriptRunner::new(store.clone(), shutdown_rx.clone());
    let uploads = Uploads {
        store: store.clone(),
        dir: attachments.clone(),
    };
    let file_edits = FileEdits::load(&config.data_dir)
        .map_err(|error| StartError::DataDir(format!("file edits switch: {error}")))?;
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
        folder_locks: folder_locks.clone(),
        token,
        limiter: RateLimiter::new(),
        pair_limiter: RateLimiter::new(),
        peer_client: PeerClient::new(),
        shutdown: shutdown_rx.clone(),
        roots: config.roots.clone(),
        barriers: config.barriers.clone(),
        models: Default::default(),
        limits_probe: Default::default(),
        warm: warm.clone(),
        push: push.clone(),
        scripts: scripts.clone(),
        files: FileCache::default(),
        file_edits,
        search_index: IndexStore::default(),
        pull_requests: Default::default(),
        commands: CommandCatalog::default(),
        uploads: uploads.clone(),
        checkpoints: checkpoints.clone(),
        rewinds: Rewinds {
            store: store.clone(),
            adapters: adapters.clone(),
            checkpoints: checkpoints.clone(),
            warm: warm.clone(),
            recovering: boot.recovering.clone(),
            folders: folder_locks.clone(),
            scheduler: scheduler.clone(),
            barriers: config.barriers.clone(),
        },
    });
    let router = build_router(app, config.web_dir.as_deref(), &config.dev_origins);
    let (listener, addr) = bind_listener(config.bind).await?;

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
    let worktrees_task = tokio::spawn(reconcile_at_boot(
        store.clone(),
        config.barriers.clone(),
        folder_locks.clone(),
    ));
    let dispatcher = Arc::new(Dispatcher {
        store,
        adapters,
        active_runs: active_runs.clone(),
        scheduler: scheduler.clone(),
        barriers: config.barriers,
        recovering: boot.recovering,
        folder_locks,
        warm: warm.clone(),
        attachments,
        checkpoints,
    });
    let scheduler_task = tokio::spawn(run_scheduler(dispatcher, shutdown_rx.clone()));

    tokio::spawn(watch_events(push, shutdown_rx.clone()));
    tokio::spawn(sweep_attachments(uploads, shutdown_rx.clone()));
    let reaper = tokio::spawn(reap_warm_chats(warm.clone(), shutdown_rx));

    scheduler.notify_one();
    tracing::info!(%addr, recovered = boot.recovered, restores = recovered, "zenro serving");

    Ok(RunningServer {
        addr,
        token: revealed,
        shutdown,
        active_runs,
        serve,
        scheduler: scheduler_task,
        reconcile: reconcile_task,
        worktrees: worktrees_task,
        warm,
        reaper,
        scripts,
        _lock: lock,
    })
}
