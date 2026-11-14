#![allow(clippy::unwrap_used, clippy::expect_used)]

#[path = "codex-approval.rs"]
mod approval;
#[path = "approval-session.rs"]
mod approval_session;
#[path = "background-notes.rs"]
mod background_notes;
#[path = "codex-compact.rs"]
mod compact;
#[path = "codex-controls.rs"]
mod controls;
#[path = "default-reset.rs"]
mod default_reset;
#[path = "effort-reset.rs"]
mod effort_reset;
#[path = "codex-exit.rs"]
mod exit;
#[path = "fake-codex.rs"]
mod fake_codex;
#[path = "codex-fork.rs"]
mod fork;
#[path = "held-frames.rs"]
mod held_frames;
#[path = "codex-interrupt.rs"]
mod interrupt;
#[path = "interrupt-early.rs"]
mod interrupt_early;
#[path = "codex-outcomes.rs"]
mod outcomes;
#[path = "codex-probe.rs"]
mod probe;
#[path = "codex-question.rs"]
mod question;
#[path = "question-edge.rs"]
mod question_edge;
#[path = "codex-reconcile.rs"]
mod reconcile;
#[path = "reconcile-id.rs"]
mod reconcile_id;
#[path = "reconcile-thread.rs"]
mod reconcile_thread;
#[path = "codex-reference.rs"]
mod reference;
#[path = "resume-lost.rs"]
mod resume_lost;
#[path = "codex-review.rs"]
mod review;
#[path = "shown-text.rs"]
mod shown_text;
#[path = "start-ownership.rs"]
mod start_ownership;
#[path = "codex-stdout.rs"]
mod stdout;
#[path = "codex-steer.rs"]
mod steer;
#[path = "steer-decline.rs"]
mod steer_decline;
#[path = "steer-input.rs"]
mod steer_input;
#[path = "steer-refused.rs"]
mod steer_refused;
#[path = "codex-subagents.rs"]
mod subagents;
#[path = "t3-wire.rs"]
mod t3_wire;
#[path = "codex-turn.rs"]
mod turn;
#[path = "turn-resume.rs"]
mod turn_resume;
#[path = "codex-warm.rs"]
mod warm;
#[path = "warm-end.rs"]
mod warm_end;
#[path = "warm-stale.rs"]
mod warm_stale;
