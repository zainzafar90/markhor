#![allow(clippy::unwrap_used, clippy::expect_used)]

mod approval;
mod approval_edges;
mod compact;
mod controls;
mod exit;
mod fake_opencode;
mod form;
mod form_edges;
mod interrupt;
mod model;
#[path = "process-gone.rs"]
mod process_gone;
#[path = "prompt-images.rs"]
mod prompt_images;
mod reconcile;
mod reference;
mod shared;
mod steer;
mod subagents;
mod turn;
