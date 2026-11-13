use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::access::device_seen::run_seen_flush;
use crate::acp::reload::watch_acp_agents;
use crate::attachment::sweep::sweep_attachments;
use crate::dispatch::scheduler::{Dispatcher, run_scheduler};
use crate::files::cache::drop_idle_listings;
use crate::push::watch::watch_events;
use crate::run::reconcile::{Asked, Reconciler, reconcile_all};
use crate::schedule::timer::run_schedule_loop;
use crate::server_app::App;
use crate::transfer::recover::keep_resolving;
use crate::update::schedule::run_daily;
use crate::warm::reaper::reap_warm_chats;
use crate::worktree::ctx::WorktreeCtx;
use crate::worktree::maintenance::maintain_worktrees;

/* the schedule loop is awaited at shutdown */
pub fn spawn_background(app: &Arc<App>, shutdown: watch::Receiver<bool>) -> JoinHandle<()> {
    tokio::spawn(watch_events(app.push.clone(), shutdown.clone()));
    tokio::spawn(keep_resolving(app.clone()));
    tokio::spawn(run_seen_flush(app.clone()));
    tokio::spawn(run_daily(app.updates.clone(), shutdown.clone()));
    tokio::spawn(drop_idle_listings(app.clone(), shutdown.clone()));
    tokio::spawn(watch_acp_agents(
        app.submit.adapters.clone(),
        app.data_dir.clone(),
        shutdown.clone(),
    ));
    tokio::spawn(sweep_attachments(app.uploads.clone(), shutdown));

    tokio::spawn(run_schedule_loop(app.clone()))
}

pub struct Workers {
    pub reconcile: JoinHandle<()>,
    pub worktrees: JoinHandle<()>,
    pub scheduler: JoinHandle<()>,
    pub reaper: JoinHandle<()>,
}

pub fn spawn_workers(
    dispatcher: Arc<Dispatcher>,
    worktree_ctx: WorktreeCtx,
    asked: Vec<Asked>,
    reconcile_timeout: Duration,
    shutdown: watch::Receiver<bool>,
) -> Workers {
    let reconciler = Reconciler {
        store: dispatcher.store.clone(),
        recovering: dispatcher.recovering.clone(),
        scheduler: dispatcher.scheduler.clone(),
        timeout: reconcile_timeout,
    };
    let worktrees = maintain_worktrees(worktree_ctx, shutdown.clone());
    let reaper = reap_warm_chats(dispatcher.warm.clone(), shutdown.clone());

    Workers {
        reconcile: tokio::spawn(reconcile_all(reconciler, asked)),
        worktrees: tokio::spawn(worktrees),
        scheduler: tokio::spawn(run_scheduler(dispatcher, shutdown)),
        reaper: tokio::spawn(reaper),
    }
}

pub fn start_previews(
    local_only: bool,
    bind: std::net::SocketAddr,
    data_dir: &std::path::Path,
    shutdown: &watch::Receiver<bool>,
) -> crate::preview::registry::Previews {
    crate::preview::registry::Previews::new(
        local_only.then_some(bind.ip()),
        data_dir.to_path_buf(),
        crate::preview::slot::Limits::default(),
        shutdown.clone(),
    )
}
