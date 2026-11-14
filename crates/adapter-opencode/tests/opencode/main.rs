#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "opencode-approval.rs"]
mod approval;
#[path = "approval-edges.rs"]
mod approval_edges;
#[path = "approval-gate.rs"]
mod approval_gate;
#[path = "approval-gate-signal.rs"]
mod approval_gate_signal;
#[path = "approval-reply-slow.rs"]
mod approval_reply_slow;
#[path = "approval-retry.rs"]
mod approval_retry;
#[path = "background-tasks.rs"]
mod background_tasks;
#[path = "opencode-busy.rs"]
mod busy;
#[path = "opencode-command-recovery.rs"]
mod command_recovery;
#[path = "opencode-commands.rs"]
mod commands;
#[path = "opencode-compact.rs"]
mod compact;
#[path = "opencode-controls.rs"]
mod controls;
#[path = "opencode-diagnostics.rs"]
mod diagnostics;
#[path = "opencode-exit.rs"]
mod exit;
#[path = "opencode-failures.rs"]
mod failures;
#[path = "fake-opencode.rs"]
mod fake_opencode;
#[path = "opencode-fork.rs"]
mod fork;
#[path = "fork-deep.rs"]
mod fork_deep;
#[path = "fork-kept.rs"]
mod fork_kept;
#[path = "fork-move.rs"]
mod fork_move;
#[path = "fork-tail.rs"]
mod fork_tail;
#[path = "opencode-form.rs"]
mod form;
#[path = "form-edges.rs"]
mod form_edges;
#[path = "opencode-interrupt.rs"]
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
#[path = "model-folder.rs"]
mod model_folder;
#[path = "nested-children.rs"]
mod nested_children;
#[path = "process-gone.rs"]
mod process_gone;
#[path = "prompt-id.rs"]
mod prompt_id;
#[path = "prompt-images.rs"]
mod prompt_images;
#[path = "opencode-reconcile.rs"]
mod reconcile;
#[path = "opencode-reference.rs"]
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
#[path = "opencode-steer.rs"]
mod steer;
#[path = "steer-reconnect.rs"]
mod steer_reconnect;
#[path = "steer-retract.rs"]
mod steer_retract;
#[path = "stop-confirm.rs"]
mod stop_confirm;
#[path = "opencode-subagents.rs"]
mod subagents;
#[path = "t3-wire.rs"]
mod t3_wire;
#[path = "opencode-tolerance.rs"]
mod tolerance;
#[path = "opencode-turn.rs"]
mod turn;
#[path = "opencode-watchdog.rs"]
mod watchdog;
