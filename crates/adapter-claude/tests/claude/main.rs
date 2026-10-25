#![allow(clippy::unwrap_used, clippy::expect_used)]

mod approval;
mod args;
mod commands;
mod compact;
#[path = "default-model.rs"]
mod default_model;
mod exit;
mod fake_claude;
mod interrupt;
mod limits;
mod outcomes;
mod question;
#[path = "question-edge.rs"]
mod question_edge;
mod reconcile;
mod reference;
mod session;
mod startup;
mod subagents;
mod turn;
mod warm;
#[path = "warm-reuse.rs"]
mod warm_reuse;
