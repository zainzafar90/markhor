#[path = "fake-adapter.rs"]
mod fake_adapter;
#[path = "fake-barriers.rs"]
mod fake_barriers;
#[path = "fake-script.rs"]
mod fake_script;
#[path = "fake-turn.rs"]
mod fake_turn;

pub use fake_adapter::FakeAdapter;
pub use fake_barriers::{Barriers, Point};
pub use fake_script::{APPROVAL_DIRECTIVE, HANG_DIRECTIVE, Script, Step};
