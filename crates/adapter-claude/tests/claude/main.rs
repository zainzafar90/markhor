#![allow(clippy::unwrap_used, clippy::expect_used)]

mod approval;
mod args;
#[path = "background-work.rs"]
mod background_work;
mod commands;
mod compact;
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
mod session;
mod startup;
mod steer;
#[path = "steer-boundary.rs"]
mod steer_boundary;
mod subagents;
mod turn;
mod warm;
#[path = "warm-reuse.rs"]
mod warm_reuse;
