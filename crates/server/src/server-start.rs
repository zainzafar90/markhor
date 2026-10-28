use std::sync::Arc;

use tokio::sync::{Notify, watch};

use crate::access::rate_limit::RateLimiter;
use crate::access::token::load_or_create_token;
use crate::account::service::Accounts;
use crate::agent_cli::state::AgentCli;
use crate::attachment::files::AttachmentDir;
use crate::attachment::upload::Uploads;
use crate::checkpoint::Checkpoints;
use crate::command::submit::SubmitContext;
use crate::composer::catalog::CommandCatalog;
use crate::dispatch::active_runs::ActiveRuns;
use crate::dispatch::folder_locks::FolderLocks;
use crate::dispatch::scheduler::{Dispatcher, run_scheduler};
use crate::files::cache::FileCache;
use crate::http::router::build_router;
use crate::mcp::listener::start_listener;
use crate::mcp::sessions::McpSessions;
use crate::notes::listen::listen_notes;
use crate::peer::client::PeerClient;
use crate::preview::registry::Previews;
use crate::preview::slot::Limits;
use crate::project_search::index_store::IndexStore;
use crate::push::hub::PushHub;
use crate::rewind::Rewinds;
use crate::run::{boot::recover_at_boot, reconcile::Reconciler, reconcile::reconcile_all};
use crate::scripts::runner::ScriptRunner;
use crate::server_app::App;
use crate::server_running::{ServerTasks, shutdown_drains};
use crate::server_start_background::spawn_background;
use crate::server_start_bind::{bind_listener, serve_http};
use crate::server_start_data_dir::{load_file_edits, prepare_data_dir};
pub use crate::server_start_error::StartError;
pub use crate::server_start_types::{RunningServer, ServerConfig};
use crate::store::{handle::Store, lock::lock_data_dir, open::DATABASE_FILE};
pub use crate::terminal::config::TerminalConfig;
use crate::terminal::registry::Terminals;
use crate::warm::{chats::WarmChats, reaper::reap_warm_chats};
use crate::worktree::reconcile::reconcile_at_boot;

pub async fn start_server(mut config: ServerConfig) -> Result<RunningServer, StartError> {
    config.data_dir = prepare_data_dir(&config.data_dir)?;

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
    let agent_cli = AgentCli::new(
        config.agent_cli.clone(),
        store.clone(),
        adapters.clone(),
        warm.clone(),
        scheduler.clone(),
    );
    agent_cli.note_cut(&boot).await?;
    let accounts = Accounts::new(&store, &config.data_dir, &config.agent_cli, &warm);
    let push = PushHub::open(&config.data_dir, store.clone())
        .await
        .map_err(StartError::Push)?;
    let active_runs = Arc::new(ActiveRuns::default());
    let (shutdown, shutdown_rx) = watch::channel(false);
    let revealed = token.reveal().to_owned();
    let scripts = ScriptRunner::new(store.clone(), shutdown_rx.clone());
    let file_edits = load_file_edits(&config.data_dir)?;
    let local_only = !config.terminal.public_bind;
    let previews = Previews::new(
        local_only.then_some(config.bind.ip()),
        config.data_dir.clone(),
        Limits::default(),
        shutdown_rx.clone(),
    );
    let terminals = Terminals::new(store.clone(), shutdown_rx.clone(), config.terminal);
    let mcp = McpSessions::default();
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
        schedule_wake: Arc::new(Notify::new()),
        folder_locks: folder_locks.clone(),
        token,
        limiter: RateLimiter::new(),
        pair_limiter: RateLimiter::new(),
        link_limiter: RateLimiter::for_pairing_links(),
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
        terminals: terminals.clone(),
        agent_cli: agent_cli.clone(),
        accounts: accounts.clone(),
        previews: previews.clone(),
        local_only,
        mcp: mcp.clone(),
        transfers: Default::default(),
        commands: CommandCatalog::default(),
        uploads: Uploads::new(store.clone(), attachments.clone()),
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
    let schedule_loop = spawn_background(&app, shutdown_rx.clone());
    let router = build_router(app.clone(), config.web_dir.as_deref(), &config.dev_origins);
    let (listener, addr) = bind_listener(config.bind).await?;

    previews.set_server_port(addr.port());
    let agent_tools = start_listener(app.clone(), shutdown_rx.clone()).await?;
    let serve = serve_http(listener, router, shutdown_rx.clone());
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
        agent_cli: agent_cli.clone(),
        accounts,
        attachments,
        checkpoints,
        mcp,
    });
    let scheduler_task = tokio::spawn(run_scheduler(dispatcher, shutdown_rx.clone()));
    let reaper = tokio::spawn(reap_warm_chats(warm.clone(), shutdown_rx));

    scheduler.notify_one();
    tracing::info!(%addr, recovered = boot.recovered, restores = recovered, "zenro serving");

    Ok(RunningServer {
        addr,
        token: revealed,
        shutdown,
        active_runs,
        warm: warm.clone(),
        drains: shutdown_drains(ServerTasks {
            serve,
            agent_tools: agent_tools.serve,
            schedule_loop,
            scheduler: scheduler_task,
            reconcile: reconcile_task,
            worktrees: worktrees_task,
            scripts,
            terminals,
            reaper,
            warm,
            agent_cli,
        }),
        _lock: lock,
    })
}
