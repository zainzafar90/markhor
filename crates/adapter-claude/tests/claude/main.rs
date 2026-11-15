#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "account-history.rs"]
mod account_history;
#[path = "claude-approval.rs"]
mod approval;
#[path = "approval-null.rs"]
mod approval_null;
#[path = "approval-session.rs"]
mod approval_session;
#[path = "claude-args.rs"]
mod args;
#[path = "background-notes.rs"]
mod background_notes;
#[path = "background-work.rs"]
mod background_work;
#[path = "claude-commands.rs"]
mod commands;
#[path = "claude-compact.rs"]
mod compact;
#[path = "compact-recovery.rs"]
mod compact_recovery;
#[path = "default-model.rs"]
mod default_model;
#[path = "claude-exit.rs"]
mod exit;
#[path = "fake-claude.rs"]
mod fake_claude;
#[path = "claude-fork.rs"]
mod fork;
#[path = "claude-idle-compact.rs"]
mod idle_compact;
#[path = "claude-images.rs"]
mod images;
#[path = "claude-interrupt.rs"]
mod interrupt;
#[path = "claude-limits.rs"]
mod limits;
#[path = "claude-options.rs"]
mod options;
#[path = "claude-outcomes.rs"]
mod outcomes;
#[path = "parked-reply.rs"]
mod parked_reply;
#[path = "claude-question.rs"]
mod question;
#[path = "question-edge.rs"]
mod question_edge;
#[path = "claude-reconcile.rs"]
mod reconcile;
#[path = "reconcile-started.rs"]
mod reconcile_started;
#[path = "reconcile-steer.rs"]
mod reconcile_steer;
#[path = "recovered-text.rs"]
mod recovered_text;
#[path = "claude-reference.rs"]
mod reference;
#[path = "retirement-cancellation.rs"]
mod retirement_cancellation;
#[path = "claude-retry.rs"]
mod retry;
#[path = "claude-session.rs"]
mod session;
#[path = "session-ownership.rs"]
mod session_ownership;
#[path = "start-ownership.rs"]
mod start_ownership;
#[path = "claude-startup.rs"]
mod startup;
#[path = "claude-steer.rs"]
mod steer;
#[path = "steer-boundary.rs"]
mod steer_boundary;
#[path = "steer-decline.rs"]
mod steer_decline;
#[path = "steer-refused.rs"]
mod steer_refused;
#[path = "stop-task.rs"]
mod stop_task;
#[path = "claude-subagents.rs"]
mod subagents;
#[path = "t3-wire.rs"]
mod t3_wire;
#[path = "claude-thinking.rs"]
mod thinking;
#[path = "claude-turn.rs"]
mod turn;
#[path = "wake-approval.rs"]
mod wake_approval;
#[path = "wake-cancellation.rs"]
mod wake_cancellation;
#[path = "claude-warm.rs"]
mod warm;
#[path = "warm-exited.rs"]
mod warm_exited;
#[path = "warm-mcp.rs"]
mod warm_mcp;
#[path = "warm-mode.rs"]
mod warm_mode;
#[path = "warm-reuse.rs"]
mod warm_reuse;
