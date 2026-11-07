#![allow(clippy::unwrap_used, clippy::expect_used)]

mod approval;
#[path = "approval-edges.rs"]
mod approval_edges;
#[path = "approval-gate.rs"]
mod approval_gate;
#[path = "approval-gate-signal.rs"]
mod approval_gate_signal;
mod busy;
mod compact;
mod controls;
mod diagnostics;
mod exit;
mod failures;
#[path = "fake-opencode.rs"]
mod fake_opencode;
mod fork;
#[path = "fork-tail.rs"]
mod fork_tail;
mod form;
#[path = "form-edges.rs"]
mod form_edges;
mod interrupt;
#[path = "live-shell.rs"]
mod live_shell;
#[path = "lost-session.rs"]
mod lost_session;
#[path = "mcp-slow.rs"]
mod mcp_slow;
#[path = "model-cli.rs"]
mod model_cli;
#[path = "model-default-reset.rs"]
mod model_default_reset;
#[path = "nested-children.rs"]
mod nested_children;
#[path = "process-gone.rs"]
mod process_gone;
#[path = "prompt-id.rs"]
mod prompt_id;
#[path = "prompt-images.rs"]
mod prompt_images;
mod reconcile;
mod reference;
#[path = "retry-stop.rs"]
mod retry_stop;
#[path = "server-idle.rs"]
mod server_idle;
#[path = "server-life.rs"]
mod server_life;
#[path = "server-owner.rs"]
mod server_owner;
#[path = "shared-server-turns.rs"]
mod shared_server_turns;
#[path = "shell-live.rs"]
mod shell_live;
#[path = "shown-text.rs"]
mod shown_text;
mod steer;
#[path = "steer-reconnect.rs"]
mod steer_reconnect;
#[path = "steer-retract.rs"]
mod steer_retract;
#[path = "stop-confirm.rs"]
mod stop_confirm;
mod subagents;
mod tolerance;
mod turn;
mod watchdog;
