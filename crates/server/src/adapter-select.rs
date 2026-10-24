use std::sync::Arc;

use zenro_adapter_claude::ClaudeAdapter;
use zenro_adapter_codex::CodexAdapter;
use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::adapter::Adapter;
use zenro_contract::harness::Harness;

/* first entry is the default harness */
#[derive(Clone)]
pub struct Adapters {
    entries: Vec<(Harness, Arc<dyn Adapter>)>,
}

impl Adapters {
    pub fn new(entries: Vec<(Harness, Arc<dyn Adapter>)>) -> Result<Self, String> {
        if entries.is_empty() {
            return Err("at least one harness must be enabled".to_owned());
        }

        for (index, (harness, _)) in entries.iter().enumerate() {
            if entries[..index].iter().any(|(seen, _)| seen == harness) {
                return Err(format!("harness {} is enabled twice", harness.as_str()));
            }
        }

        Ok(Self { entries })
    }

    pub fn default_harness(&self) -> Harness {
        self.entries[0].0
    }

    pub fn harnesses(&self) -> Vec<Harness> {
        self.entries.iter().map(|(harness, _)| *harness).collect()
    }

    pub fn get(&self, harness: Harness) -> Option<&Arc<dyn Adapter>> {
        self.entries
            .iter()
            .find(|(enabled, _)| *enabled == harness)
            .map(|(_, adapter)| adapter)
    }
}

pub fn select_adapters(harnesses: &[Harness], barriers: Arc<Barriers>) -> Result<Adapters, String> {
    let entries = harnesses
        .iter()
        .map(|harness| Ok((*harness, build_adapter(*harness, barriers.clone())?)))
        .collect::<Result<Vec<_>, String>>()?;

    Adapters::new(entries)
}

/* the one place a new adapter gets wired */
fn build_adapter(harness: Harness, barriers: Arc<Barriers>) -> Result<Arc<dyn Adapter>, String> {
    match harness {
        Harness::Claude => Ok(Arc::new(ClaudeAdapter::from_env())),
        Harness::Codex => Ok(Arc::new(CodexAdapter::from_env())),
        Harness::Fake => Ok(FakeAdapter::new(barriers)),
        /* integrator: OpenCodeAdapter from_env goes here */
        Harness::Opencode => Err(format!(
            "harness {} is not built into this zenro yet",
            harness.as_str()
        )),
    }
}
