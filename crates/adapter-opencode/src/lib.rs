#[path = "opencode-adapter.rs"]
mod adapter;
#[path = "opencode-approval.rs"]
mod approval;
#[path = "approval-api.rs"]
mod approval_api;
#[path = "approval-drive.rs"]
mod approval_drive;
#[path = "approval-recover.rs"]
mod approval_recover;
#[path = "ask-replies.rs"]
mod ask_replies;
#[path = "opencode-auth.rs"]
mod auth;
#[path = "background-poll.rs"]
mod background_poll;
#[path = "background-watch.rs"]
mod background_watch;
#[path = "opencode-bus.rs"]
mod bus;
#[path = "command-api.rs"]
mod command_api;
#[path = "command-files.rs"]
mod command_files;
#[path = "command-files-read.rs"]
mod command_files_read;
#[path = "command-turn-ref.rs"]
mod command_turn_ref;
#[path = "context-window.rs"]
mod context_window;
#[path = "opencode-dedupe.rs"]
mod dedupe;
#[path = "opencode-drive.rs"]
mod drive;
#[path = "drive-quiet.rs"]
mod drive_quiet;
#[path = "drive-step.rs"]
mod drive_step;
#[path = "opencode-ending.rs"]
mod ending;
#[path = "opencode-failure.rs"]
mod failure;
#[path = "fork-boundary.rs"]
mod fork_boundary;
#[path = "fork-cut.rs"]
mod fork_cut;
#[path = "opencode-form.rs"]
mod form;
#[path = "form-answer.rs"]
mod form_answer;
#[path = "form-drive.rs"]
mod form_drive;
#[path = "fresh-start.rs"]
mod fresh_start;
#[path = "opencode-group.rs"]
mod group;
#[path = "opencode-history.rs"]
mod history;
#[path = "history-judge.rs"]
mod history_judge;
#[path = "history-read.rs"]
mod history_read;
#[path = "opencode-http.rs"]
mod http;
#[path = "opencode-interrupt.rs"]
mod interrupt;
#[path = "opencode-launch.rs"]
mod launch;
#[path = "opencode-listen.rs"]
mod listen;
#[path = "mcp-status.rs"]
mod mcp_status;
#[path = "model-list.rs"]
mod model_list;
#[path = "model-list-cli.rs"]
mod model_list_cli;
#[path = "model-list-cli-run.rs"]
mod model_list_cli_run;
#[path = "model-list-images.rs"]
mod model_list_images;
#[path = "model-list-live.rs"]
mod model_list_live;
#[path = "opencode-normalize.rs"]
mod normalize;
#[cfg(test)]
#[path = "normalize-tests.rs"]
mod normalize_tests;
#[path = "opencode-payload.rs"]
mod payload;
#[path = "prompt-api.rs"]
mod prompt_api;
#[path = "prompt-files.rs"]
mod prompt_files;
#[path = "prompt-id.rs"]
mod prompt_id;
#[path = "opencode-ready.rs"]
mod ready;
#[path = "opencode-reconcile.rs"]
mod reconcile;
#[path = "opencode-recover.rs"]
mod recover;
#[path = "opencode-reference.rs"]
mod reference;
#[path = "opencode-reference-links.rs"]
mod reference_links;
#[cfg(test)]
#[path = "reference-tests.rs"]
mod reference_tests;
#[path = "opencode-reply.rs"]
mod reply;
#[path = "retry-stop.rs"]
mod retry_stop;
#[path = "opencode-rfc3339.rs"]
mod rfc3339;
#[path = "opencode-server.rs"]
mod server;
#[path = "server-diagnostics.rs"]
mod server_diagnostics;
#[path = "server-gate.rs"]
mod server_gate;
#[path = "server-idle.rs"]
mod server_idle;
#[path = "server-lease.rs"]
mod server_lease;
#[path = "server-register.rs"]
mod server_register;
#[path = "server-start.rs"]
mod server_start;
#[path = "session-api.rs"]
mod session_api;
#[path = "session-busy.rs"]
mod session_busy;
#[path = "session-copy.rs"]
mod session_copy;
#[path = "session-fork.rs"]
mod session_fork;
#[path = "session-listing.rs"]
mod session_listing;
#[path = "session-open.rs"]
mod session_open;
#[path = "session-schema.rs"]
mod session_schema;
#[path = "session-schema-tests.rs"]
#[cfg(test)]
mod session_schema_tests;
#[cfg(test)]
#[path = "session-snapshot-tests.rs"]
mod session_snapshot_tests;
#[path = "session-sql.rs"]
mod session_sql;
#[path = "session-store.rs"]
mod session_store;
#[cfg(test)]
#[path = "session-store-bounds-tests.rs"]
mod session_store_bounds_tests;
#[cfg(test)]
#[path = "session-store-tests.rs"]
mod session_store_tests;
#[cfg(test)]
#[path = "session-wal-tests.rs"]
mod session_wal_tests;
#[path = "opencode-setup.rs"]
mod setup;
#[path = "shell-live.rs"]
mod shell_live;
#[path = "opencode-sse.rs"]
mod sse;
#[path = "steer-drive.rs"]
mod steer_drive;
#[path = "steer-inbox.rs"]
mod steer_inbox;
#[path = "steer-retract.rs"]
mod steer_retract;
#[path = "opencode-subagents.rs"]
mod subagents;
#[path = "opencode-timeouts.rs"]
mod timeouts;
#[path = "opencode-turn.rs"]
mod turn;
#[path = "turn-controls.rs"]
mod turn_controls;
#[path = "turn-lost.rs"]
mod turn_lost;
#[path = "opencode-turn-send.rs"]
mod turn_send;
#[path = "opencode-wire.rs"]
mod wire;

pub use adapter::{OpenCodeAdapter, Timeouts};
pub use launch::BINARY_ENV;
pub use prompt_id::prompt_message_id;
pub use ready::{MINIMUM as MINIMUM_VERSION, UPGRADE as UPGRADE_HINT};
pub use session_store::{OpenCodeSessions, is_session_id};
