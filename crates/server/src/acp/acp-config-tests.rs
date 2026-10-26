use std::os::unix::fs::PermissionsExt;

use super::*;

fn spec(id: &str) -> AcpAgentSpec {
    AcpAgentSpec {
        id: AcpAgentId::parse(id).unwrap(),
        label: id.to_uppercase(),
        command: PathBuf::from("/usr/bin/true"),
        args: vec!["acp".to_owned()],
        env_allow: vec!["HERMES_HOME".to_owned()],
    }
}

#[test]
fn no_file_means_no_agents_and_nothing_to_start() {
    let dir = tempfile::tempdir().unwrap();

    assert_eq!(load_agents(dir.path()).unwrap(), Vec::new());
}

#[test]
fn an_added_agent_loads_back_exactly_and_the_file_is_private() {
    let dir = tempfile::tempdir().unwrap();

    add_agent(dir.path(), spec("hermes")).unwrap();

    assert_eq!(load_agents(dir.path()).unwrap(), vec![spec("hermes")]);

    let mode = std::fs::metadata(dir.path().join(AGENTS_FILE))
        .unwrap()
        .permissions()
        .mode();

    assert_eq!(mode & 0o777, 0o600);
}

#[test]
fn adding_the_same_id_replaces_it_and_remove_forgets_it() {
    let dir = tempfile::tempdir().unwrap();
    let changed = AcpAgentSpec {
        args: vec!["acp".to_owned(), "--stdio".to_owned()],
        ..spec("hermes")
    };

    add_agent(dir.path(), spec("hermes")).unwrap();
    add_agent(dir.path(), spec("gemini")).unwrap();
    add_agent(dir.path(), changed.clone()).unwrap();

    let loaded = load_agents(dir.path()).unwrap();

    assert_eq!(loaded.len(), 2);
    assert!(loaded.contains(&changed));
    assert!(remove_agent(dir.path(), &changed.id).unwrap());
    assert!(!remove_agent(dir.path(), &changed.id).unwrap());
    assert_eq!(load_agents(dir.path()).unwrap().len(), 1);
}

#[test]
fn a_hand_edited_file_with_a_relative_command_stops_startup_instead_of_loading() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(AGENTS_FILE);

    std::fs::write(
        &path,
        r#"{"agents":[{"id":"hermes","label":"H","command":"hermes","args":[],"env_allow":[]}]}"#,
    )
    .unwrap();
    std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600)).unwrap();

    let error = load_agents(dir.path()).unwrap_err();

    assert!(error.contains("absolute path"), "{error}");
}

#[test]
fn an_unknown_field_or_a_duplicate_id_or_a_loose_mode_stops_startup() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(AGENTS_FILE);
    let write = |text: &str, mode: u32| {
        std::fs::write(&path, text).unwrap();
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(mode)).unwrap();
    };
    let agent = r#"{"id":"h","label":"H","command":"/usr/bin/true","args":[],"env_allow":[]}"#;

    write(&format!(r#"{{"agents":[{agent}],"shell":"sh"}}"#), 0o600);
    assert!(load_agents(dir.path()).is_err());

    write(&format!(r#"{{"agents":[{agent},{agent}]}}"#), 0o600);
    assert!(load_agents(dir.path()).unwrap_err().contains("twice"));

    write(&format!(r#"{{"agents":[{agent}]}}"#), 0o644);
    assert!(load_agents(dir.path()).unwrap_err().contains("0600"));
}

#[test]
fn a_cap_failure_leaves_the_file_as_it_was() {
    let dir = tempfile::tempdir().unwrap();

    for index in 0..MAX_AGENTS {
        add_agent(dir.path(), spec(&format!("a{index}"))).unwrap();
    }

    let before = load_agents(dir.path()).unwrap();

    assert!(add_agent(dir.path(), spec("one-too-many")).is_err());
    assert_eq!(load_agents(dir.path()).unwrap(), before);
    assert!(
        add_agent(dir.path(), spec("a0")).is_ok(),
        "replacing is not adding"
    );
}
