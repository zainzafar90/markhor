#[path = "access/access-module.rs"]
mod access;
#[path = "account/account-module.rs"]
mod account;
#[path = "acp/acp-module.rs"]
mod acp;
#[path = "agent-cli/agent-cli-module.rs"]
mod agent_cli;
#[path = "approval/approval-module.rs"]
mod approval;
#[path = "attachment/attachment-module.rs"]
mod attachment;
#[path = "checkpoint/checkpoint-module.rs"]
mod checkpoint;
#[path = "command/command-module.rs"]
mod command;
#[path = "composer/composer-module.rs"]
mod composer;
#[path = "conversation/conversation-module.rs"]
mod conversation;
#[path = "dispatch/dispatch-module.rs"]
mod dispatch;
#[path = "history/history-module.rs"]
mod history;

#[path = "fan-out/fan-out-module.rs"]
mod fan_out;
#[path = "files/folder-files-module.rs"]
mod files;

#[path = "find/find-module.rs"]
mod find;

#[path = "git/git-module.rs"]
mod git;

#[path = "http/http-module.rs"]
mod http;

#[path = "import/import-module.rs"]
mod import;

#[path = "journal/journal-module.rs"]
mod journal;

#[path = "mcp/mcp-module.rs"]
mod mcp;

#[path = "notes/notes-module.rs"]
mod notes;

#[path = "preview/preview-module.rs"]
mod preview;

#[path = "process/process-module.rs"]
mod process;

#[path = "project-search/project-search-module.rs"]
mod project_search;

#[path = "queue/queue-module.rs"]
mod queue;

#[path = "handoff/handoff-module.rs"]
mod handoff;

#[path = "rebuild/rebuild-module.rs"]
mod rebuild;

#[path = "rewind/rewind-module.rs"]
mod rewind;

mod models {
    #[path = "model-catalog.rs"]
    pub mod catalog;
    #[path = "model-favourites.rs"]
    pub mod favourites;
}

#[path = "peer/peer-module.rs"]
mod peer;
#[path = "transfer/transfer-module.rs"]
mod transfer;

#[path = "project/project-module.rs"]
mod project;

#[path = "pull-request/pull-request-module.rs"]
mod pull_request;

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

#[path = "schedule/schedule-module.rs"]
mod schedule;

#[path = "scripts/script-module.rs"]
mod scripts;

#[path = "share/share-module.rs"]
mod share;

#[path = "store/store-module.rs"]
mod store;

#[path = "sync/sync-module.rs"]
mod sync;

#[path = "terminal/terminal-module.rs"]
mod terminal;

#[path = "todo/todo-module.rs"]
mod todo;

mod timeline {
    #[path = "timeline-bookmark.rs"]
    pub mod bookmark;
    #[path = "timeline-bookmark-list.rs"]
    pub mod bookmark_list;
    #[path = "timeline-preview.rs"]
    pub mod preview;
    #[path = "timeline-turn-cache.rs"]
    pub mod turn_cache;
    #[path = "timeline-turn-changes.rs"]
    pub mod turn_changes;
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
#[path = "server-drains.rs"]
mod server_drains;
#[path = "server-running.rs"]
mod server_running;
#[path = "server-start.rs"]
mod server_start;
#[path = "server-start-background.rs"]
mod server_start_background;
#[path = "server-start-bind.rs"]
mod server_start_bind;
#[path = "server-start-data-dir.rs"]
mod server_start_data_dir;
#[path = "server-start-error.rs"]
mod server_start_error;
#[path = "server-start-types.rs"]
mod server_start_types;

pub use adapter_select::{Adapters, select_adapters, select_adapters_with};
pub use admin_cli::{AdminCommand, run_admin};
pub use agent_cli::config::AgentCliConfig;
pub use project::paths::WorkspaceRoots;
pub use run::reconcile::RECONCILE_TIMEOUT;
pub use serve_cli::{Cli, CliCommand, ServeArgs, serve_config};
pub use server_start::{RunningServer, ServerConfig, StartError, TerminalConfig, start_server};
pub use store::schema::SCHEMA_VERSION;
