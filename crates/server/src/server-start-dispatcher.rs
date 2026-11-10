use std::sync::Arc;

use crate::attachment::files::AttachmentDir;
use crate::dispatch::recovering::Recovering;
use crate::dispatch::scheduler::Dispatcher;
use crate::server_app::App;

pub fn dispatcher_for(
    app: &App,
    recovering: Arc<Recovering>,
    attachments: AttachmentDir,
) -> Arc<Dispatcher> {
    Arc::new(Dispatcher {
        store: app.store.clone(),
        adapters: app.submit.adapters.clone(),
        active_runs: app.submit.active_runs.clone(),
        scheduler: app.scheduler.clone(),
        schedule_wake: app.schedule_wake.clone(),
        barriers: app.barriers.clone(),
        recovering,
        folder_locks: app.folder_locks.clone(),
        warm: app.warm.clone(),
        agent_cli: app.agent_cli.clone(),
        accounts: app.accounts.clone(),
        attachments,
        checkpoints: app.checkpoints.clone(),
        mcp: app.mcp.clone(),
        search_index: app.search_index.clone(),
        commands: app.commands.clone(),
    })
}
