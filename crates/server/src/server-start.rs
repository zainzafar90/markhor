use std::sync::Arc;

use tokio::sync::{Notify, watch};

use crate::access::proof_keys::DeviceProofs;
use crate::access::{device_seen::SeenBook, token::load_or_create_token};
use crate::access::{rate_limit::RateLimiter, rate_limit_keyed::KeyedLimiter};
use crate::account::service::Accounts;
use crate::agent_cli::state::AgentCli;
use crate::attachment::{files::AttachmentDir, upload::Uploads};
use crate::checkpoint::Checkpoints;
use crate::command::submit::SubmitContext;
use crate::dispatch::{active_runs::ActiveRuns, folder_locks::FolderLocks};
use crate::files::cache::FileCache;
use crate::mcp::sessions::McpSessions;
use crate::notes::listen::listen_notes;
use crate::peer::client::PeerClient;
use crate::project_search::index_store::IndexStore;
use crate::push::hub::PushHub;
use crate::rewind::Rewinds;
use crate::run::boot::recover_at_boot;
use crate::scripts::runner::ScriptRunner;
use crate::server_app::App;
use crate::server_running::{ServerTasks, shutdown_drains};
use crate::server_start_background::{spawn_background, spawn_workers};
use crate::server_start_bind::{ListenSettings, listen};
use crate::server_start_data_dir::{load_file_edits, prepare_data_dir};
use crate::server_start_dispatcher::dispatcher_for;
pub use crate::server_start_error::StartError;
pub use crate::server_start_types::{RunningServer, ServerConfig};
use crate::server_start_worktree::worktree_ctx;
use crate::store::{handle::Store, lock::lock_data_dir, open::DATABASE_FILE};
pub use crate::terminal::config::TerminalConfig;
use crate::terminal::registry::Terminals;
use crate::warm::chats::WarmChats;

pub async fn start_server(mut config: ServerConfig) -> Result<RunningServer, StartError> {
    config.data_dir = prepare_data_dir(&config.data_dir)?;
    let listen_settings = ListenSettings::from(&config);

    let lock = lock_data_dir(&config.data_dir).map_err(StartError::Locked)?;

    markhor_run_cgroup::use_data_dir(&config.data_dir);
    crate::secrets::approvals::use_data_dir(&config.data_dir);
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

    let mcp = McpSessions::default();
    let warm = WarmChats::load(store.clone(), adapters.clone(), mcp.clone()).await?;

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
    let local_only = !config.terminal.public_bind;

    let previews = crate::server_start_background::start_previews(
        local_only,
        config.bind,
        &config.data_dir,
        shutdown_rx.clone(),
    );

    let terminals = Terminals::new(store.clone(), shutdown_rx.clone(), config.terminal);
    crate::terminal::idle_setting::restore(&terminals, &config.data_dir)?;

    let app = Arc::new(App {
        store: store.clone(),
        data_dir: config.data_dir.clone(),
        submit: SubmitContext {
            store: store.clone(),
            adapters: adapters.clone(),
            scheduler: scheduler.clone(),
            active_runs: active_runs.clone(),
            folders: folder_locks.clone(),
        },
        scheduler: scheduler.clone(),
        schedule_wake: Arc::new(Notify::new()),
        folder_locks: folder_locks.clone(),
        token,
        limiter: RateLimiter::new(),
        pair_limiter: RateLimiter::new(),
        link_limiter: RateLimiter::for_pairing_links(),
        device_limiter: KeyedLimiter::new(),
        seen: SeenBook::default(),
        proofs: DeviceProofs::load(&store).await?,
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
        file_edits: load_file_edits(&config.data_dir)?,
        file_writers: Default::default(),
        search_index: IndexStore::default(),
        pull_requests: Default::default(),
        terminals: terminals.clone(),
        agent_cli: agent_cli.clone(),
        antigravity: crate::antigravity::start::antigravity_for(&config.data_dir, &adapters),
        accounts: accounts.clone(),
        previews: previews.clone(),
        local_only,
        mcp,
        transfers: Default::default(),
        worktrees: worktree_ctx(&store, &config.barriers, &folder_locks, &terminals),
        updates: crate::update::service::Updates::open(&config.data_dir)
            .map_err(StartError::Update)?,
        listen_addr: Default::default(),
        commands: Arc::default(),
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

    crate::worktree::move_recover::recover_pending(&app.worktrees).await?;

    let schedule_loop = spawn_background(&app, shutdown_rx.clone());
    let listeners = listen(app.clone(), listen_settings, shutdown_rx.clone()).await?;

    crate::maintenance::listen::write_listen(&config.data_dir, listeners.addr)
        .map_err(StartError::DataDir)?;

    let dispatcher = dispatcher_for(&app, boot.recovering, attachments);

    let workers = spawn_workers(
        dispatcher,
        app.worktrees.clone(),
        boot.asked,
        config.reconcile_timeout,
        shutdown_rx,
    );

    scheduler.notify_one();
    tracing::info!(addr = %listeners.addr, recovered = boot.recovered, restores = recovered, "markhor serving");

    Ok(RunningServer {
        addr: listeners.addr,
        token: revealed,
        shutdown,
        active_runs,
        warm: warm.clone(),
        drains: shutdown_drains(ServerTasks {
            serve: listeners.http,
            agent_tools: listeners.agent_tools.serve,
            schedule_loop,
            scheduler: workers.scheduler,
            reconcile: workers.reconcile,
            worktrees: workers.worktrees,
            scripts,
            terminals,
            reaper: workers.reaper,
            warm,
            agent_cli,
        }),
        _lock: lock,
    })
}
