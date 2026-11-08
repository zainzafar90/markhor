use markhor_adapter_fake::Barriers;
use markhor_contract::acp_agent::AcpAgentId;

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
    let mut last = None;

    add_agent(dir.path(), spec("grok")).unwrap();

    assert_eq!(reload_once(&adapters, dir.path(), &mut last), Ok(true));
    assert_eq!(ids(&adapters), vec!["hermes", "grok"]);
    assert_eq!(reload_once(&adapters, dir.path(), &mut last), Ok(false));
}

#[test]
fn a_removed_agent_leaves_the_list() {
    let dir = tempfile::tempdir().unwrap();
    let adapters = started(dir.path());
    let mut last = None;

    remove_agent(dir.path(), &AcpAgentId::parse("hermes").unwrap()).unwrap();
    add_agent(dir.path(), spec("grok")).unwrap();

    assert_eq!(reload_once(&adapters, dir.path(), &mut last), Ok(true));
    assert_eq!(ids(&adapters), vec!["grok"]);
}

#[test]
fn a_broken_file_is_refused_and_the_old_list_stays() {
    let dir = tempfile::tempdir().unwrap();
    let adapters = started(dir.path());
    let mut last = None;

    std::fs::write(dir.path().join("acp-agents.json"), "{ not json").unwrap();

    assert!(reload_once(&adapters, dir.path(), &mut last).is_err());
    assert_eq!(ids(&adapters), vec!["hermes"]);
}
