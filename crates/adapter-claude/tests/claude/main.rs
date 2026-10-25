#![allow(clippy::unwrap_used, clippy::expect_used)]

mod approval;
#[path = "approval-null.rs"]
mod approval_null;
mod args;
#[path = "background-work.rs"]
mod background_work;
mod commands;
mod compact;
#[path = "compact-recovery.rs"]
mod compact_recovery;
#[path = "default-model.rs"]
mod default_model;
mod exit;
mod fake_claude;
mod images;
mod interrupt;
mod limits;
mod outcomes;
mod question;
#[path = "question-edge.rs"]
mod question_edge;
mod reconcile;
mod reference;
#[path = "retirement-cancellation.rs"]
mod retirement_cancellation;
mod session;
#[path = "session-ownership.rs"]
mod session_ownership;
mod startup;
mod steer;
#[path = "steer-boundary.rs"]
mod steer_boundary;
mod subagents;
mod turn;
#[path = "wake-approval.rs"]
mod wake_approval;
#[path = "wake-cancellation.rs"]
mod wake_cancellation;
mod warm;
#[path = "warm-exited.rs"]
mod warm_exited;
#[path = "warm-mode.rs"]
mod warm_mode;
#[path = "warm-reuse.rs"]
mod warm_reuse;
