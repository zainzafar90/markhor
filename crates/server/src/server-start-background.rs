use std::sync::Arc;

use tokio::sync::watch;

use crate::attachment::sweep::sweep_attachments;
use crate::push::watch::watch_events;
use crate::schedule::timer::run_schedule_loop;
use crate::server_app::App;

/* loops that end with the shutdown signal */
pub fn spawn_background(app: &Arc<App>, shutdown: watch::Receiver<bool>) {
    tokio::spawn(watch_events(app.push.clone(), shutdown.clone()));
    tokio::spawn(sweep_attachments(app.uploads.clone(), shutdown));
    tokio::spawn(run_schedule_loop(app.clone()));
}
