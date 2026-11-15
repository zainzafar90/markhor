#[path = "fake-adapter.rs"]
mod fake_adapter;
#[path = "fake-barriers.rs"]
mod fake_barriers;
#[path = "fake-child.rs"]
mod fake_child;
#[path = "fake-clock.rs"]
mod fake_clock;
#[path = "fake-construct.rs"]
mod fake_construct;
#[path = "fake-context.rs"]
mod fake_context;
#[path = "fake-cuts.rs"]
mod fake_cuts;
#[path = "fake-echo.rs"]
mod fake_echo;
#[path = "fake-inspect.rs"]
mod fake_inspect;
#[path = "fake-lock.rs"]
mod fake_lock;
#[path = "fake-markdown.rs"]
mod fake_markdown;
#[path = "fake-mcp.rs"]
mod fake_mcp;
#[path = "fake-mixed.rs"]
mod fake_mixed;
#[path = "fake-notes.rs"]
mod fake_notes;
#[path = "fake-plans.rs"]
mod fake_plans;
#[path = "fake-probe.rs"]
mod fake_probe;
#[path = "fake-question.rs"]
mod fake_question;
#[path = "fake-reconcile.rs"]
mod fake_reconcile;
#[path = "fake-rng.rs"]
mod fake_rng;
#[path = "fake-script.rs"]
mod fake_script;
#[path = "fake-script-ask.rs"]
mod fake_script_ask;
#[path = "fake-sessions.rs"]
mod fake_sessions;
#[path = "fake-steer.rs"]
mod fake_steer;
#[path = "fake-stream.rs"]
mod fake_stream;
#[path = "fake-todos.rs"]
mod fake_todos;
#[path = "fake-turn.rs"]
mod fake_turn;
#[path = "fake-turn-decision.rs"]
mod fake_turn_decision;
#[path = "fake-turn-end.rs"]
mod fake_turn_end;
#[path = "fake-warm.rs"]
mod fake_warm;
#[path = "fake-work.rs"]
mod fake_work;

pub use fake_adapter::{FAKE_BOUNDARY, FakeAdapter};
pub use fake_barriers::{Barriers, Point};
pub use fake_child::CHILD_DIRECTIVE;
pub use fake_clock::ClockSkew;
pub use fake_context::{COMPACT_FAILS_DIRECTIVE, FAKE_AFTER_COMPACT, FAKE_WINDOW, echo_fill};
pub use fake_markdown::markdown_document;
pub use fake_mcp::MCP_DIR_ENV;
pub use fake_notes::FakeNotes;
pub use fake_probe::{FakeProbes, LoginSeen, ProbePlan};
pub use fake_question::{QUESTION_DIRECTIVE, echo_answer, sample_questions};
pub use fake_reconcile::{RECONCILE_DIRECTIVE, RECONCILE_ENV};
pub use fake_script::{APPROVAL_DIRECTIVE, HANG_DIRECTIVE, Script, Step};
pub use fake_sessions::{FakeSession, FakeSessions};
pub use fake_stream::STREAM_DIRECTIVE;
pub use fake_todos::TODOS_DIRECTIVE;
pub use fake_work::WORK_DIRECTIVE;
