#[path = "claude-adapter.rs"]
mod adapter;
#[path = "agent-process.rs"]
mod agent_process;
#[path = "claude-approval.rs"]
mod approval;
#[path = "available-models.rs"]
mod available_models;
#[path = "claude-binary.rs"]
mod claude_binary;
#[path = "claude-settings-read.rs"]
mod claude_settings_read;
#[path = "cli-version.rs"]
mod cli_version;
#[path = "command-list.rs"]
mod command_list;
#[path = "configured-model.rs"]
mod configured_model;
#[path = "claude-content.rs"]
mod content;
#[path = "context-window.rs"]
mod context_window;
#[path = "claude-control.rs"]
mod control;
#[path = "control-args.rs"]
mod control_args;
#[path = "claude-cut.rs"]
mod cut;
mod drive;
#[path = "claude-ending.rs"]
mod ending;
#[path = "claude-escalation.rs"]
mod escalation;
#[path = "claude-failure.rs"]
mod failure;
#[path = "fork-args.rs"]
mod fork_args;
#[path = "claude-group.rs"]
mod group;
#[path = "group-exit.rs"]
mod group_exit;
#[path = "claude-held-child.rs"]
mod held_child;
#[path = "claude-history.rs"]
mod history;
#[path = "claude-launch.rs"]
mod launch;
#[path = "claude-lease.rs"]
mod lease;
#[cfg(test)]
#[path = "log-capture-tests.rs"]
mod log_capture;
#[cfg(target_os = "macos")]
#[path = "managed-plist.rs"]
mod managed_plist;
#[path = "managed-source.rs"]
mod managed_source;
#[path = "mcp-config.rs"]
mod mcp_config;
#[path = "mcp-connect-env.rs"]
mod mcp_connect_env;
#[cfg(test)]
#[path = "mcp-connect-env-tests.rs"]
mod mcp_connect_env_tests;
#[path = "model-arg.rs"]
mod model_arg;
#[path = "model-handshake.rs"]
mod model_handshake;
#[path = "model-list.rs"]
mod model_list;
#[path = "claude-normalize.rs"]
mod normalize;
#[cfg(test)]
#[path = "normalize-image-tests.rs"]
mod normalize_image_tests;
#[cfg(test)]
#[path = "normalize-mcp-tests.rs"]
mod normalize_mcp_tests;
#[cfg(test)]
#[path = "normalize-tests.rs"]
mod normalize_tests;
#[path = "null-default.rs"]
mod null_default;
#[path = "option-settings.rs"]
mod option_settings;
#[path = "parked-agent.rs"]
mod parked_agent;
#[path = "parked-burst.rs"]
mod parked_burst;
#[path = "parked-held.rs"]
mod parked_held;
#[path = "parked-observe.rs"]
mod parked_observe;
#[path = "parked-roster.rs"]
mod parked_roster;
#[path = "parked-wakeup.rs"]
mod parked_wakeup;
#[path = "permission-args.rs"]
mod permission_args;
#[path = "permission-policy.rs"]
mod permission_policy;
#[path = "probe-models.rs"]
mod probe_models;
#[path = "process-owner.rs"]
mod process_owner;
#[path = "claude-question.rs"]
mod question;
#[path = "rate-limit.rs"]
mod rate_limit;
#[path = "reconcile-start.rs"]
mod reconcile_start;
#[path = "claude-reference.rs"]
mod reference;
#[path = "refresh-lock.rs"]
mod refresh_lock;
#[path = "result-class.rs"]
mod result_class;
#[path = "session-dirs.rs"]
mod session_dirs;
#[path = "session-folder.rs"]
mod session_folder;
#[path = "session-list.rs"]
mod session_list;
#[path = "session-lost.rs"]
mod session_lost;
#[path = "session-read.rs"]
mod session_read;
#[cfg(test)]
#[path = "session-read-tests.rs"]
mod session_read_tests;
#[path = "session-record.rs"]
mod session_record;
#[path = "session-scan.rs"]
mod session_scan;
#[path = "session-store.rs"]
mod session_store;
#[cfg(test)]
#[path = "session-test-home.rs"]
mod session_test_home;
#[cfg(test)]
#[path = "session-tests.rs"]
mod session_tests;
#[cfg(test)]
#[path = "session-title-tests.rs"]
mod session_title_tests;
#[path = "skill-dispatch.rs"]
mod skill_dispatch;
#[cfg(test)]
#[path = "skill-dispatch-tests.rs"]
mod skill_dispatch_tests;
#[path = "spawn-extras.rs"]
mod spawn_extras;
#[path = "claude-stdin.rs"]
mod stdin;
#[path = "steer-held.rs"]
mod steer_held;
#[path = "steer-inbox.rs"]
mod steer_inbox;
#[path = "steer-ledger.rs"]
mod steer_ledger;
#[path = "steer-uuid.rs"]
mod steer_uuid;
#[path = "subagent-tasks.rs"]
mod subagent_tasks;
#[cfg(test)]
#[path = "subagent-tasks-tests.rs"]
mod subagent_tasks_tests;
#[path = "claude-summary.rs"]
mod summary;
#[path = "claude-tail.rs"]
mod tail;
#[path = "task-frame.rs"]
mod task_frame;
#[path = "task-list-fill.rs"]
mod task_list_fill;
#[cfg(test)]
#[path = "task-list-fill-tests.rs"]
mod task_list_fill_tests;
#[path = "task-store.rs"]
mod task_store;
#[path = "claude-timeouts.rs"]
mod timeouts;
#[path = "claude-transcript.rs"]
mod transcript;
#[path = "claude-turn.rs"]
mod turn;
#[path = "turn-input.rs"]
mod turn_input;
#[path = "claude-usage.rs"]
mod usage;
#[path = "usage-segments.rs"]
mod usage_segments;
#[path = "claude-verdict.rs"]
mod verdict;
#[path = "verdict-turn.rs"]
mod verdict_turn;
#[path = "verdict-unseen.rs"]
mod verdict_unseen;
#[path = "claude-wire.rs"]
mod wire;
#[path = "wire-control.rs"]
mod wire_control;

pub use adapter::{ClaudeAdapter, Timeouts};
pub use claude_binary::{BINARY_ENV, configured_binary, resolve_binary};
pub use cli_version::{MINIMUM_CLI as MINIMUM_VERSION, UPGRADE_HINT};
pub use process_owner::ProcessOwner;
pub use session_store::ClaudeSessions;
pub use steer_uuid::steer_uuid;
pub use transcript::default_config_root;
