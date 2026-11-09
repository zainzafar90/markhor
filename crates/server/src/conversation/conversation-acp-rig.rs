use std::sync::Arc;

use markhor_adapter_acp::{AcpAgentSpec, AcpDirectory, Timeouts};
use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;

use crate::adapter_select::Adapters;

pub fn id(text: &str) -> AcpAgentId {
    AcpAgentId::parse(text).unwrap()
}

/* fake plus one configured acp agent, hermes */
pub fn adapters() -> Adapters {
    let spec = AcpAgentSpec {
        id: id("hermes"),
        label: "Hermes".to_owned(),
        command: "/bin/true".into(),
        args: Vec::new(),
        env_allow: Vec::new(),
    };
    let directory = AcpDirectory::new(vec![spec], Timeouts::default()).unwrap();
    let fake: Arc<dyn Adapter> = FakeAdapter::new(Barriers::new());

    Adapters::new(vec![(Harness::Fake, fake)])
        .unwrap()
        .with_acp(Arc::new(directory))
        .unwrap()
}
