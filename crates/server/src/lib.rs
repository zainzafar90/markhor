#[path = "access/access-module.rs"]
mod access;

#[path = "approval/approval-module.rs"]
mod approval;

#[path = "attachment/attachment-module.rs"]
mod attachment;

mod command {
    #[path = "command-receipt.rs"]
    pub mod receipt;
    #[path = "command-resolve.rs"]
    pub mod resolve;
    #[path = "command-status.rs"]
    pub mod status;
    #[path = "command-steer.rs"]
    pub mod steer;
    #[path = "command-submit.rs"]
    pub mod submit;
    #[path = "command-target.rs"]
    pub mod target;
    #[path = "command-wake.rs"]
    pub mod wake;
}

#[path = "composer/composer-module.rs"]
mod composer;

#[path = "conversation/conversation-module.rs"]
mod conversation;

mod dispatch {
    #[path = "active-runs.rs"]
    pub mod active_runs;
    #[path = "dispatch-outcome.rs"]
    pub mod outcome;
    #[path = "dispatch-pump.rs"]
    pub mod pump;
    #[path = "recovering-conversations.rs"]
    pub mod recovering;
    #[path = "turn-references.rs"]
    pub mod references;
    #[path = "dispatch-run.rs"]
    pub mod run;
    #[path = "dispatch-scheduler.rs"]
    pub mod scheduler;
}

mod history {
    #[path = "active-run.rs"]
    pub mod active_run;
    #[path = "blob-read.rs"]
    pub mod blob_read;
    #[path = "block-page.rs"]
    pub mod block_page;
    #[path = "block-row.rs"]
    pub mod block_row;
    #[path = "block-select.rs"]
    pub mod block_select;
    #[path = "block-user.rs"]
    pub mod block_user;
    #[path = "block-write.rs"]
    pub mod block_write;
}

#[path = "files/folder-files-module.rs"]
mod files;

mod find {
    #[path = "find-count.rs"]
    pub mod count;
    #[path = "find-query.rs"]
    pub mod query;
    #[path = "find-read.rs"]
    pub mod read;
    #[path = "find-text.rs"]
    pub mod text;
    #[path = "find-vocab.rs"]
    pub mod vocab;
}

#[path = "git/git-module.rs"]
mod git;

#[path = "http/http-module.rs"]
mod http;

#[path = "import/import-module.rs"]
mod import;

mod journal {
    #[path = "journal-append.rs"]
    pub mod append;
    #[path = "journal-read.rs"]
    pub mod read;
}

#[path = "process/process-module.rs"]
mod process;

#[path = "queue/queue-module.rs"]
mod queue;

#[path = "rebuild/rebuild-module.rs"]
mod rebuild;

mod models {
    #[path = "model-catalog.rs"]
    pub mod catalog;
    #[path = "model-favourites.rs"]
    pub mod favourites;
}

#[path = "peer/peer-module.rs"]
mod peer;

#[path = "project/project-module.rs"]
mod project;

#[path = "push/push-module.rs"]
mod push;

#[path = "question/question-module.rs"]
mod question;

#[path = "run/run-module.rs"]
mod run;

mod search {
    #[path = "search-query.rs"]
    pub mod query;
    #[path = "search-read.rs"]
    pub mod read;
    #[path = "search-snippet.rs"]
    pub mod snippet;
}

#[path = "scripts/script-module.rs"]
mod scripts;

#[path = "store/store-module.rs"]
mod store;

#[path = "todo/todo-module.rs"]
mod todo;

mod timeline {
    #[path = "timeline-bookmark.rs"]
    pub mod bookmark;
    #[path = "timeline-bookmark-list.rs"]
    pub mod bookmark_list;
    #[path = "timeline-preview.rs"]
    pub mod preview;
    #[path = "timeline-turns.rs"]
    pub mod turns;
}

mod usage {
    #[path = "chat-context.rs"]
    pub mod chat_context;
    #[path = "chat-usage.rs"]
    pub mod chat_usage;
    #[path = "limits-probe.rs"]
    pub mod limits_probe;
    #[path = "limits-read.rs"]
    pub mod limits_read;
    #[path = "limits-record.rs"]
    pub mod limits_record;
    #[path = "usage-summary.rs"]
    pub mod summary;
    #[path = "usage-summary-fold.rs"]
    pub mod summary_fold;
}

#[path = "warm/warm-module.rs"]
mod warm;

#[path = "worktree/worktree-module.rs"]
mod worktree;

#[path = "adapter-select.rs"]
mod adapter_select;
#[path = "admin-cli.rs"]
mod admin_cli;
#[path = "op-error.rs"]
mod op_error;
#[path = "probe-deadline.rs"]
mod probe_deadline;
#[path = "serve-cli.rs"]
mod serve_cli;
#[path = "server-app.rs"]
mod server_app;
#[path = "server-running.rs"]
mod server_running;
#[path = "server-start.rs"]
mod server_start;

pub use adapter_select::{Adapters, select_adapters};
pub use admin_cli::{AdminCommand, run_admin};
pub use project::paths::WorkspaceRoots;
pub use run::reconcile::RECONCILE_TIMEOUT;
pub use serve_cli::{Cli, CliCommand, ServeArgs, serve_config};
pub use server_start::{RunningServer, ServerConfig, StartError, start_server};
