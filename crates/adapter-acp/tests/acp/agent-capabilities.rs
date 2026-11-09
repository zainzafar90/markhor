use markhor_adapter_acp::AcpDirectory;
use markhor_contract::acp_agent::{AcpAgentId, AcpAgentReach};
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

    assert!(
        directory
            .capabilities_for(Some(&id("lists")))
            .model_in_place
    );
    assert!(
        !directory
            .capabilities_for(Some(&id("silent")))
            .model_in_place
    );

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

#[tokio::test]
async fn status_goes_from_untried_to_reachable_with_the_agents_version() {
    let fake = FakeAcp::new(json!({}));
    let directory = AcpDirectory::new(vec![fake.spec()], fast()).unwrap();
    let before = directory.infos().remove(0);

    assert_eq!(before.status.unwrap().reach, AcpAgentReach::Untried);

    let mut request = fake.request("hi");

    request.spawn.acp_agent = Some(id("hermes"));

    let mut handle = directory.start_turn(request).unwrap();

    run_to_end(&mut handle).await;

    let after = directory.infos().remove(0);
    let status = after.status.unwrap();

    assert_eq!(status.reach, AcpAgentReach::Reachable);
    assert_eq!(status.version.as_deref(), Some("1"));
}

#[tokio::test]
async fn an_agent_that_cannot_launch_is_listed_as_failed() {
    let fake = FakeAcp::new(json!({}));
    let mut spec = fake.spec();

    spec.command = "/nonexistent/acp-agent".into();

    let directory = AcpDirectory::new(vec![spec], fast()).unwrap();
    let mut request = fake.request("hi");

    request.spawn.acp_agent = Some(id("hermes"));

    assert!(directory.start_turn(request).is_err());

    let status = directory.infos().remove(0).status.unwrap();

    assert_eq!(status.reach, AcpAgentReach::Failed);
    assert!(!status.failure.unwrap().contains("nonexistent"));
}
