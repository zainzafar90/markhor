use std::sync::Arc;
use std::time::Duration;

use tokio::sync::watch;
use tokio::task::JoinHandle;

use crate::access::device_seen::run_seen_flush;
use crate::attachment::sweep::sweep_attachments;
use crate::dispatch::scheduler::{Dispatcher, run_scheduler};
use crate::push::watch::watch_events;
use crate::run::reconcile::{Asked, Reconciler, reconcile_all};
use crate::schedule::timer::run_schedule_loop;
use crate::server_app::App;
use crate::transfer::recover::keep_resolving;
use crate::warm::reaper::reap_warm_chats;
use crate::worktree::reconcile::reconcile_at_boot;

/* the schedule loop is awaited at shutdown */
pub fn spawn_background(app: &Arc<App>, shutdown: watch::Receiver<bool>) -> JoinHandle<()> {
    tokio::spawn(watch_events(app.push.clone(), shutdown.clone()));
    tokio::spawn(keep_resolving(app.clone()));
    tokio::spawn(run_seen_flush(app.clone()));
    tokio::spawn(sweep_attachments(app.uploads.clone(), shutdown));

    tokio::spawn(run_schedule_loop(app.clone()))
}

/* the boot-time and long-running tasks shutdown stops or aborts */
pub struct Workers {
    pub reconcile: JoinHandle<()>,
    pub worktrees: JoinHandle<()>,
    pub scheduler: JoinHandle<()>,
    pub reaper: JoinHandle<()>,
}

pub fn spawn_workers(
    dispatcher: Arc<Dispatcher>,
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
    let worktrees = reconcile_at_boot(
        dispatcher.store.clone(),
        dispatcher.barriers.clone(),
        dispatcher.folder_locks.clone(),
    );
    let reaper = reap_warm_chats(dispatcher.warm.clone(), shutdown.clone());

    Workers {
        reconcile: tokio::spawn(reconcile_all(reconciler, asked)),
        worktrees: tokio::spawn(worktrees),
        scheduler: tokio::spawn(run_scheduler(dispatcher, shutdown)),
        reaper: tokio::spawn(reaper),
    }
}
