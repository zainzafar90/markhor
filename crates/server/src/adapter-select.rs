use std::sync::Arc;

use zenro_adapter_claude::ClaudeAdapter;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::adapter::Adapter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
pub enum AdapterKind {
    Fake,
    Claude,
}

pub struct SelectedAdapter {
    pub adapter: Arc<dyn Adapter>,
    pub harness: &'static str,
}

/* the one place a new adapter gets wired */
pub fn select_adapter(kind: AdapterKind, barriers: Arc<Barriers>) -> SelectedAdapter {
    match kind {
        AdapterKind::Fake => SelectedAdapter {
            adapter: FakeAdapter::new(barriers),
            harness: "fake",
        },
        AdapterKind::Claude => SelectedAdapter {
            adapter: Arc::new(ClaudeAdapter::from_env()),
            harness: "claude",
        },
    }
}
