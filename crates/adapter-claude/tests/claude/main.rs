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
#[path = "parked-reply.rs"]
mod parked_reply;
mod question;
#[path = "question-edge.rs"]
mod question_edge;
mod reconcile;
#[path = "recovered-text.rs"]
mod recovered_text;
mod reference;
mod session;
#[path = "session-ownership.rs"]
mod session_ownership;
mod startup;
mod steer;
#[path = "steer-boundary.rs"]
mod steer_boundary;
#[path = "steer-decline.rs"]
mod steer_decline;
mod subagents;
mod turn;
mod warm;
#[path = "warm-reuse.rs"]
mod warm_reuse;
