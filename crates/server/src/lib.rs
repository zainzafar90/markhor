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

mod conversation {
    #[path = "conversation-create.rs"]
    pub mod create;
    #[path = "conversation-input.rs"]
    pub mod input;
    #[path = "conversation-list.rs"]
    pub mod list;
    #[path = "conversation-rename.rs"]
    pub mod rename;
    #[path = "conversation-title.rs"]
    pub mod title;
}

mod dispatch {
    #[path = "active-runs.rs"]
    pub mod active_runs;
    #[path = "dispatch-pump.rs"]
    pub mod pump;
    #[path = "recovering-conversations.rs"]
    pub mod recovering;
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

mod http {
    #[path = "http-error.rs"]
    pub mod error;
    #[path = "event-stream.rs"]
    pub mod event_stream;
    #[path = "query-number.rs"]
    pub mod query_number;
    #[path = "question-routes.rs"]
    pub mod question_routes;
    #[path = "read-routes.rs"]
    pub mod read_routes;
    #[path = "http-router.rs"]
    pub mod router;
    #[path = "write-routes.rs"]
    pub mod write_routes;
}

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
    #[path = "queue-resume.rs"]
    pub mod resume;
    #[path = "queue-state.rs"]
    pub mod state;
}

mod rebuild {
    #[path = "rebuild-blocks.rs"]
    pub mod blocks;
    #[path = "rebuild-event.rs"]
    pub mod event;
    #[path = "rebuild-projections.rs"]
    pub mod projections;
    #[path = "rebuild-questions.rs"]
    pub mod questions;
    #[path = "rebuild-state.rs"]
    pub mod state;
}

#[path = "question/question-module.rs"]
mod question;

mod run {
    #[path = "run-boot.rs"]
    pub mod boot;
    #[path = "run-coalesce.rs"]
    pub mod coalesce;
    #[path = "run-reconcile.rs"]
    pub mod reconcile;
    #[path = "run-reconcile-apply.rs"]
    pub mod reconcile_apply;
    #[path = "run-reconcile-pending.rs"]
    pub mod reconcile_pending;
    #[path = "run-record.rs"]
    pub mod record;
    #[path = "run-recovery.rs"]
    pub mod recovery;
    #[path = "run-tools.rs"]
    pub mod tools;
}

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
    #[path = "store-schema-runs.rs"]
    pub mod schema_runs;
    #[path = "store-schema-workspace.rs"]
    pub mod schema_workspace;
}

#[path = "adapter-select.rs"]
mod adapter_select;
#[path = "admin-cli.rs"]
mod admin_cli;
#[path = "op-error.rs"]
mod op_error;
#[path = "serve-cli.rs"]
mod serve_cli;
#[path = "server-app.rs"]
mod server_app;
#[path = "server-start.rs"]
mod server_start;

pub use adapter_select::{Adapters, select_adapters};
pub use admin_cli::{AdminCommand, run_admin};
pub use run::reconcile::RECONCILE_TIMEOUT;
pub use serve_cli::{Cli, CliCommand, ServeArgs, serve_config};
pub use server_start::{RunningServer, ServerConfig, StartError, start_server};
