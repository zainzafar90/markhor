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

#[test]
fn an_acp_chat_must_name_an_agent_this_server_has() {
    let adapters = adapters();

    assert_eq!(
        acp_choice(Harness::Acp, Some(&id("hermes")), &adapters).unwrap(),
        Some(id("hermes"))
    );
    assert!(acp_choice(Harness::Acp, None, &adapters).is_err());
    assert!(acp_choice(Harness::Acp, Some(&id("gemini")), &adapters).is_err());
}

#[test]
fn no_other_harness_may_carry_an_agent() {
    let adapters = adapters();

    assert!(acp_choice(Harness::Fake, Some(&id("hermes")), &adapters).is_err());
    assert_eq!(acp_choice(Harness::Fake, None, &adapters).unwrap(), None);
}

#[test]
fn a_stored_id_that_is_not_valid_is_a_persistence_error_not_a_default() {
    assert!(stored_acp_agent(Some("../x".to_owned())).is_err());
    assert_eq!(stored_acp_agent(None).unwrap(), None);
    assert_eq!(
        stored_acp_agent(Some("hermes".to_owned())).unwrap(),
        Some(id("hermes"))
    );
}

#[test]
fn places_that_pick_only_a_harness_refuse_acp_instead_of_storing_a_chat_with_no_agent() {
    assert!(refuse_bare_acp(Harness::Acp, "a project default").is_err());
    assert!(refuse_bare_acp(Harness::Codex, "a project default").is_ok());
    assert!(crate::project::input::chosen_harness(&adapters(), Some(Harness::Acp)).is_err());
}
