use std::time::Duration;

use markhor_adapter_acp::AcpAgentSpec;
use markhor_adapter_fake::Barriers;
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;

use super::*;
use crate::acp::config::{add_agent, remove_agent};
use crate::adapter_select::select_adapters_with;

fn spec(id: &str) -> AcpAgentSpec {
    AcpAgentSpec {
        id: AcpAgentId::parse(id).unwrap(),
        label: id.to_uppercase(),
        command: PathBuf::from("/usr/bin/true"),
        args: Vec::new(),
        env_allow: Vec::new(),
    }
}

fn started(dir: &Path) -> Adapters {
    add_agent(dir, spec("hermes")).unwrap();

    let acp = load_agents(dir).unwrap();

    select_adapters_with(&[Harness::Fake, Harness::Acp], Barriers::new(), acp).unwrap()
}

fn ids(adapters: &Adapters) -> Vec<String> {
    adapters
        .acp_agents()
        .into_iter()
        .map(|agent| agent.id.to_string())
        .collect()
}

#[test]
fn an_agent_added_to_the_file_goes_live_without_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let adapters = started(dir.path());

    add_agent(dir.path(), spec("grok")).unwrap();

    assert_eq!(reload_once(&adapters, dir.path()), Ok(true));
    assert_eq!(ids(&adapters), vec!["hermes", "grok"]);
    assert_eq!(reload_once(&adapters, dir.path()), Ok(false));
}

#[test]
fn a_removed_agent_leaves_the_list() {
    let dir = tempfile::tempdir().unwrap();
    let adapters = started(dir.path());

    remove_agent(dir.path(), &AcpAgentId::parse("hermes").unwrap()).unwrap();
    add_agent(dir.path(), spec("grok")).unwrap();

    assert_eq!(reload_once(&adapters, dir.path()), Ok(true));
    assert_eq!(ids(&adapters), vec!["grok"]);
}

#[test]
fn a_broken_file_is_refused_and_the_old_list_stays() {
    let dir = tempfile::tempdir().unwrap();
    let adapters = started(dir.path());

    std::fs::write(dir.path().join("acp-agents.json"), "{ not json").unwrap();

    assert!(reload_once(&adapters, dir.path()).is_err());
    assert_eq!(ids(&adapters), vec!["hermes"]);
}

#[test]
fn the_first_agent_added_after_start_goes_live_without_a_restart() {
    let dir = tempfile::tempdir().unwrap();
    let adapters = select_adapters_with(&[Harness::Fake], Barriers::new(), Vec::new()).unwrap();

    assert!(adapters.get(Harness::Acp).is_none());

    add_agent(dir.path(), spec("hermes")).unwrap();

    assert_eq!(reload_once(&adapters, dir.path()), Ok(true));
    assert!(adapters.get(Harness::Acp).is_some());
    assert_eq!(adapters.harnesses(), vec![Harness::Fake, Harness::Acp]);
    assert_eq!(ids(&adapters), vec!["hermes"]);

    remove_agent(dir.path(), &AcpAgentId::parse("hermes").unwrap()).unwrap();

    assert_eq!(reload_once(&adapters, dir.path()), Ok(true));
    assert!(adapters.get(Harness::Acp).is_none());
}

const FAST: Duration = Duration::from_millis(20);

async fn settle() {
    tokio::time::sleep(FAST * 10).await;
}

#[tokio::test]
async fn the_next_list_sees_an_edit_with_no_timer_or_wake() {
    let dir = tempfile::tempdir().unwrap();
    let adapters = Arc::new(started(dir.path()));

    add_agent(dir.path(), spec("grok")).unwrap();

    let listed = list_acp_agents(&adapters, dir.path()).await;

    assert_eq!(listed.len(), 2);
    assert_eq!(listed[1].id.to_string(), "grok");
}

#[tokio::test]
async fn a_first_agent_enables_the_acp_harness_on_that_list() {
    let dir = tempfile::tempdir().unwrap();
    let adapters =
        Arc::new(select_adapters_with(&[Harness::Fake], Barriers::new(), Vec::new()).unwrap());

    add_agent(dir.path(), spec("hermes")).unwrap();
    list_acp_agents(&adapters, dir.path()).await;

    assert!(adapters.harnesses().contains(&Harness::Acp));
}

#[tokio::test]
async fn a_wake_reloads_the_file_and_nothing_else_does() {
    let dir = tempfile::tempdir().unwrap();
    let adapters =
        Arc::new(select_adapters_with(&[Harness::Fake], Barriers::new(), Vec::new()).unwrap());
    let (stop, shutdown) = watch::channel(false);
    let task = tokio::spawn(watch_acp_agents(
        adapters.clone(),
        dir.path().to_path_buf(),
        shutdown,
    ));

    settle().await;
    add_agent(dir.path(), spec("hermes")).unwrap();
    settle().await;

    assert!(ids(&adapters).is_empty(), "the file was polled");

    adapters.acp_config_changed();
    settle().await;

    assert_eq!(ids(&adapters), vec!["hermes"]);

    stop.send(true).unwrap();
    task.await.unwrap();
}
