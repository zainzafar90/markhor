use std::sync::Arc;

use markhor_adapter_acp::{AcpAgentSpec, AcpDirectory, Timeouts};
use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::Adapter;

use super::*;

fn id(text: &str) -> AcpAgentId {
    AcpAgentId::parse(text).unwrap()
}

fn adapters() -> Adapters {
    let spec = AcpAgentSpec {
        id: id("gemini"),
        label: "Gemini".to_owned(),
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

#[test]
fn an_acp_chat_needs_its_own_agent_on_the_target() {
    let adapters = adapters();

    assert!(agent_available(
        &adapters,
        Harness::Acp,
        Some(&id("gemini"))
    ));
    assert!(!agent_available(
        &adapters,
        Harness::Acp,
        Some(&id("hermes"))
    ));
    assert!(!agent_available(&adapters, Harness::Acp, None));
    assert!(agent_available(&adapters, Harness::Fake, None));
}
