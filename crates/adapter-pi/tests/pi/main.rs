#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "pi-boundary.rs"]
mod boundary;
#[path = "pi-commands.rs"]
mod commands;
#[path = "pi-compact.rs"]
mod compact;
#[path = "pi-dialogs.rs"]
mod dialogs;
#[path = "pi-exit.rs"]
mod exit;
#[path = "fake-pi.rs"]
mod fake_pi;
#[path = "pi-fork.rs"]
mod fork;
#[path = "pi-images.rs"]
mod images;
#[path = "pi-interrupt.rs"]
mod interrupt;
#[path = "pi-liveness.rs"]
mod liveness;
#[path = "pi-outcomes.rs"]
mod outcomes;
#[path = "pi-reconcile.rs"]
mod reconcile;
#[path = "pi-reference.rs"]
mod reference;
#[path = "session-lost.rs"]
mod session_lost;
#[path = "shown-text.rs"]
mod shown_text;
#[path = "pi-startup.rs"]
mod startup;
#[path = "pi-stdout.rs"]
mod stdout;
#[path = "pi-steer.rs"]
mod steer;
#[path = "steer-decline.rs"]
mod steer_decline;
#[path = "steer-gap.rs"]
mod steer_gap;
#[path = "pi-turn.rs"]
mod turn;
#[path = "pi-warm.rs"]
mod warm;
#[path = "t3-compaction.rs"]
mod t3_compaction;
#[path = "start-ownership.rs"]
mod start_ownership;
#[path = "t3-wire.rs"]
mod t3_wire;
#[path = "warm-barrier.rs"]
mod warm_barrier;
#[path = "warm-parked.rs"]
mod warm_parked;
