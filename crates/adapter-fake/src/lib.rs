#[path = "fake-adapter.rs"]
mod fake_adapter;
#[path = "fake-barriers.rs"]
mod fake_barriers;
#[path = "fake-script.rs"]
mod fake_script;

pub use fake_adapter::FakeAdapter;
pub use fake_barriers::{Barriers, Point};
pub use fake_script::{HANG_DIRECTIVE, Script, Step};
