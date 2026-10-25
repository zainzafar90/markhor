mod access {
    #[path = "access-auth.rs"]
    pub mod auth;
    #[path = "bind-guard.rs"]
    pub mod bind_guard;
    #[path = "cors-policy.rs"]
    pub mod cors;
    #[path = "pair-url.rs"]
    pub mod pair_url;
    #[path = "rate-limit.rs"]
    pub mod rate_limit;
    #[path = "access-token.rs"]
    pub mod token;
}

#[path = "approval/approval-module.rs"]
mod approval;

mod command {
    #[path = "command-receipt.rs"]
    pub mod receipt;
    #[path = "command-resolve.rs"]
    pub mod resolve;
    #[path = "command-status.rs"]
    pub mod status;
    #[path = "command-submit.rs"]
    pub mod submit;
    #[path = "command-target.rs"]
    pub mod target;
}

#[path = "conversation/conversation-module.rs"]
mod conversation;

mod dispatch {
    #[path = "active-runs.rs"]
    pub mod active_runs;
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
    #[path = "blob-read.rs"]
    pub mod blob_read;
    #[path = "block-page.rs"]
    pub mod block_page;
    #[path = "block-row.rs"]
    pub mod block_row;
    #[path = "block-write.rs"]
    pub mod block_write;
}

#[path = "git/git-module.rs"]
mod git;

#[path = "http/http-module.rs"]
mod http;

mod journal {
    #[path = "journal-append.rs"]
    pub mod append;
    #[path = "journal-read.rs"]
    pub mod read;
}

mod process {
    #[path = "process-leftovers.rs"]
    pub mod leftovers;
    #[path = "process-marker.rs"]
    pub mod marker;
    #[path = "process-own.rs"]
    pub mod own;
    #[path = "process-record.rs"]
    pub mod record;
    #[path = "process-stop.rs"]
    pub mod stop;
}

mod queue {
    #[path = "queue-claim.rs"]
    pub mod claim;
    #[path = "queue-edit.rs"]
    pub mod edit;
    #[path = "queue-move.rs"]
    pub mod reorder;
    #[path = "queue-resume.rs"]
    pub mod resume;
    #[path = "queue-state.rs"]
    pub mod state;
}

#[path = "rebuild/rebuild-module.rs"]
mod rebuild;

mod models {
    #[path = "model-catalog.rs"]
    pub mod catalog;
}

#[path = "project/project-module.rs"]
mod project;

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

mod store {
    #[path = "store-backup.rs"]
    pub mod backup;
    #[path = "store-handle.rs"]
    pub mod handle;
    #[path = "store-lock.rs"]
    pub mod lock;
    #[path = "store-migrate.rs"]
    pub mod migrate;
    #[path = "store-open.rs"]
    pub mod open;
    #[path = "store-restore.rs"]
    pub mod restore;
    #[path = "store-restore-stage.rs"]
    pub mod restore_stage;
    #[path = "store-schema.rs"]
    pub mod schema;
    #[path = "store-schema-controls.rs"]
    pub mod schema_controls;
    #[path = "store-schema-harness.rs"]
    pub mod schema_harness;
    #[path = "store-schema-limits.rs"]
    pub mod schema_limits;
    #[path = "store-schema-marks.rs"]
    pub mod schema_marks;
    #[path = "store-schema-runs.rs"]
    pub mod schema_runs;
    #[path = "store-schema-settings.rs"]
    pub mod schema_settings;
    #[path = "store-schema-usage.rs"]
    pub mod schema_usage;
    #[path = "store-schema-workspace.rs"]
    pub mod schema_workspace;
}

mod usage {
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
#[path = "server-start.rs"]
mod server_start;

pub use adapter_select::{Adapters, select_adapters};
pub use admin_cli::{AdminCommand, run_admin};
pub use project::paths::WorkspaceRoots;
pub use run::reconcile::RECONCILE_TIMEOUT;
pub use serve_cli::{Cli, CliCommand, ServeArgs, serve_config};
pub use server_start::{RunningServer, ServerConfig, StartError, start_server};
