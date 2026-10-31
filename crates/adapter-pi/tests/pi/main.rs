#![allow(clippy::unwrap_used, clippy::expect_used)]

mod commands;
mod compact;
mod dialogs;
mod exit;
#[path = "fake-pi.rs"]
mod fake_pi;
mod fork;
mod images;
mod interrupt;
mod liveness;
mod outcomes;
mod reconcile;
mod reference;
#[path = "session-lost.rs"]
mod session_lost;
#[path = "shown-text.rs"]
mod shown_text;
mod startup;
mod stdout;
mod steer;
#[path = "steer-decline.rs"]
mod steer_decline;
#[path = "steer-gap.rs"]
mod steer_gap;
mod turn;
mod warm;
#[path = "warm-barrier.rs"]
mod warm_barrier;
#[path = "warm-parked.rs"]
mod warm_parked;
