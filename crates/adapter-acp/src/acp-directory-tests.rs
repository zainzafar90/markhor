use std::path::PathBuf;
use std::sync::Arc;

use super::*;

fn spec(id: &str, label: &str) -> AcpAgentSpec {
    AcpAgentSpec {
        id: AcpAgentId::parse(id).unwrap(),
        label: label.to_owned(),
        command: PathBuf::from("/usr/bin/true"),
        args: Vec::new(),
        env_allow: Vec::new(),
    }
}

fn id(text: &str) -> AcpAgentId {
    AcpAgentId::parse(text).unwrap()
}

fn labels(directory: &AcpDirectory) -> Vec<String> {
    directory
        .infos()
        .into_iter()
        .map(|info| info.label)
        .collect()
}

#[test]
fn a_replaced_list_adds_changes_and_drops_agents() {
    let directory = AcpDirectory::new(
        vec![spec("hermes", "Hermes"), spec("grok", "Grok")],
        Timeouts::default(),
    )
    .unwrap();

    directory
        .replace(vec![spec("hermes", "Hermes 2"), spec("devin", "Devin")])
        .unwrap();

    assert_eq!(labels(&directory), vec!["Hermes 2", "Devin"]);
    assert!(directory.agent(&id("grok")).is_none());
}

#[test]
fn an_agent_whose_spec_did_not_change_keeps_its_adapter() {
    let directory = AcpDirectory::new(vec![spec("hermes", "Hermes")], Timeouts::default()).unwrap();
    let before = directory.agent(&id("hermes")).unwrap();

    directory
        .replace(vec![spec("hermes", "Hermes"), spec("grok", "Grok")])
        .unwrap();

    assert!(Arc::ptr_eq(
        &before,
        &directory.agent(&id("hermes")).unwrap()
    ));
}

#[test]
fn a_bad_list_is_refused_and_the_old_one_stays() {
    let directory = AcpDirectory::new(vec![spec("hermes", "Hermes")], Timeouts::default()).unwrap();
    let twice = vec![spec("grok", "Grok"), spec("grok", "Grok again")];

    assert!(directory.replace(twice).is_err());
    assert_eq!(labels(&directory), vec!["Hermes"]);
}
