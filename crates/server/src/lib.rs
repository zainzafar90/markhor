#[path = "access/access-module.rs"]
mod access;
#[path = "account/account-module.rs"]
mod account;
#[path = "acp/acp-module.rs"]
mod acp;
#[path = "agent-cli/agent-cli-module.rs"]
mod agent_cli;
#[path = "antigravity/antigravity-module.rs"]
mod antigravity;
#[path = "approval/approval-module.rs"]
mod approval;
#[path = "attachment/attachment-module.rs"]
mod attachment;
#[path = "background/background-module.rs"]
mod background;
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

#[path = "chat-group/chat-group-module.rs"]
mod chat_group;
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

#[path = "maintenance/maintenance-module.rs"]
mod maintenance;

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

#[path = "pages/pages-module.rs"]
mod pages;
#[path = "peer/peer-module.rs"]
mod peer;
#[path = "remote/remote-module.rs"]
mod remote;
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

#[path = "secrets/secrets-module.rs"]
pub mod secrets;

#[path = "share/share-module.rs"]
mod share;

#[path = "store/store-module.rs"]
mod store;

#[path = "sync/sync-module.rs"]
mod sync;

#[path = "terminal/terminal-module.rs"]
mod terminal;

#[path = "theme/theme-module.rs"]
mod theme;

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

#[path = "tailnet/tailnet-module.rs"]
pub mod tailnet;
#[path = "update/update-module.rs"]
mod update;

#[path = "usage/usage-module.rs"]
mod usage;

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
#[path = "server-start-dispatcher.rs"]
mod server_start_dispatcher;
#[path = "server-start-error.rs"]
mod server_start_error;
#[path = "server-start-types.rs"]
mod server_start_types;
#[path = "server-start-worktree.rs"]
mod server_start_worktree;

pub use adapter_select::{Adapters, select_adapters, select_adapters_with};
pub use admin_cli::{AdminCommand, run_admin};
pub use agent_cli::config::AgentCliConfig;
pub use find::hidden_store::fill_chat_marks;
pub use maintenance::cli::{StatusArgs, StatusOutcome, run_status};
pub use maintenance::doctor::{DoctorArgs, run_doctor};
pub use maintenance::doctor_check::CodedOutcome;
pub use maintenance::service::{ServiceCommand, run_service};
pub use project::paths::WorkspaceRoots;
pub use remote::run::{RemoteArgs, run_remote};
pub use run::reconcile::RECONCILE_TIMEOUT;
pub use serve_cli::{Cli, CliCommand, ServeArgs, serve_config};
pub use server_start::{RunningServer, ServerConfig, StartError, TerminalConfig, start_server};
pub use store::schema::SCHEMA_VERSION;
pub use store::schema_agent_limits::V_AGENT_LIMITS;
pub use store::schema_agent_options::V_AGENT_OPTIONS;
pub use store::schema_agent_updates::V_AGENT_UPDATES;
pub use store::schema_auto_resume::V_AUTO_RESUME;
pub use store::schema_background_tasks::V_BACKGROUND_TASKS;
pub use store::schema_cache_notice::V_CACHE_NOTICE;
pub use store::schema_chat_order::V_CHAT_ORDER;
pub use store::schema_checkpoint_names::V_NAME_BYTES;
pub use store::schema_clone_url::V_CLONE_URL;
pub use store::schema_create_fetch::V_CREATE_FETCH;
pub use store::schema_find_hidden::V_FIND_HIDDEN;
pub use store::schema_idle_compaction::V_IDLE_COMPACTION;
pub use store::schema_own_mcp::V_OWN_MCP;
pub use store::schema_owned_processes::V_OWNED_PROCESSES;
pub use store::schema_project_defaults::V_PROJECT_DEFAULTS;
pub use store::schema_proof_keys::V_PROOF_KEYS;
pub use store::schema_run_end_seq::V_RUN_END_SEQ;
pub use store::schema_run_retries::V_RUN_RETRIES;
pub use store::schema_run_spawns::V_RUN_SPAWNS;
pub use store::schema_session_owners::V_SESSION_OWNERS;
pub use store::schema_shelf::V_SHELF;
pub use store::schema_show_enabled::{V_SHOW_DEFAULT_ON, V_SHOW_ENABLED};
pub use store::schema_transcript_boundary::V_TRANSCRIPT_BOUNDARY;
pub use store::schema_transfer_account::V_TRANSFER_ACCOUNT;
