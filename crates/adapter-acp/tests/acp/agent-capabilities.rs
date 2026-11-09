use markhor_adapter_acp::AcpDirectory;
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::adapter::Adapter;
use serde_json::json;

use crate::fake_acp::{FakeAcp, fast, run_to_end};

fn listing() -> serde_json::Value {
    json!({ "init_meta": { "modelState": { "currentModelId": "a" } } })
}

fn id(text: &str) -> AcpAgentId {
    AcpAgentId::parse(text).unwrap()
}

#[tokio::test]
async fn each_agent_reports_what_its_own_initialize_advertised() {
    let lists = FakeAcp::new(listing());
    let silent = FakeAcp::new(json!({}));
    let mut first = lists.unverified_spec();
    let mut second = silent.unverified_spec();

    first.id = id("lists");
    second.id = id("silent");

    let directory = AcpDirectory::new(vec![first, second], fast()).unwrap();

    for (fake, name) in [(&lists, "lists"), (&silent, "silent")] {
        let mut request = fake.request("hi");

        request.spawn.acp_agent = Some(id(name));

        let mut handle = directory.start_turn(request).unwrap();

        run_to_end(&mut handle).await;
    }

    assert!(directory.capabilities_for(Some(&id("lists"))).model_in_place);
    assert!(!directory.capabilities_for(Some(&id("silent"))).model_in_place);

    let flags: Vec<_> = directory
        .infos()
        .iter()
        .map(|info| info.capabilities.unwrap().model_in_place)
        .collect();

    assert_eq!(flags, [true, false]);
}

#[tokio::test]
async fn an_agent_not_yet_started_keeps_the_fixed_defaults() {
    let fake = FakeAcp::new(listing());
    let directory = AcpDirectory::new(vec![fake.spec()], fast()).unwrap();
    let caps = directory.capabilities_for(Some(&id("hermes")));

    assert!(!caps.model_in_place && !caps.steer && !caps.fork);
    assert!(fake.methods().is_empty());
}
