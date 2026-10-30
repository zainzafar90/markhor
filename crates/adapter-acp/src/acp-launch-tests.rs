use std::ffi::OsString;
use std::path::PathBuf;

use markhor_contract::acp_agent::AcpAgentId;

use super::*;

fn spec() -> AcpAgentSpec {
    AcpAgentSpec {
        id: AcpAgentId::parse("hermes").unwrap(),
        label: "Hermes".to_owned(),
        command: PathBuf::from("/bin/echo"),
        args: vec!["acp".to_owned(), "--stdio".to_owned()],
        env_allow: vec!["HERMES_HOME".to_owned()],
    }
}

fn world(name: &str) -> Option<OsString> {
    match name {
        "PATH" | "HOME" | "HERMES_HOME" | "OPENAI_API_KEY" | "MARKHOR_MCP_TOKEN" => {
            Some(OsString::from(format!("v-{name}")))
        }
        _ => None,
    }
}

fn envs(command: &Command) -> Vec<String> {
    let mut names: Vec<String> = command
        .as_std()
        .get_envs()
        .filter_map(|(name, value)| value.map(|_| name.to_string_lossy().into_owned()))
        .collect();

    names.sort();
    names
}

#[test]
fn the_agent_gets_only_base_env_the_allowlist_and_the_origin_marker() {
    let command = agent_command(&spec(), "/", Some("chat-1"), world);

    assert_eq!(
        envs(&command),
        ["HERMES_HOME", "HOME", "MARKHOR_ORIGIN", "PATH"]
    );
}

#[test]
fn a_secret_in_the_servers_env_never_reaches_an_agent_that_was_not_given_it() {
    let command = agent_command(&spec(), "/", None, world);
    let names = envs(&command);

    assert!(!names.contains(&"OPENAI_API_KEY".to_owned()));
    assert!(!names.contains(&"MARKHOR_MCP_TOKEN".to_owned()));
    assert!(!names.contains(&"MARKHOR_ORIGIN".to_owned()));
}

#[test]
fn the_argv_is_exactly_the_configured_list_with_no_shell_in_between() {
    let command = agent_command(&spec(), "/", None, world);
    let std = command.as_std();
    let args: Vec<_> = std.get_args().collect();

    assert_eq!(std.get_program(), "/bin/echo");
    assert_eq!(args, ["acp", "--stdio"]);
}

#[test]
fn a_missing_binary_is_binary_not_found_not_a_spawn_failure() {
    let missing = AcpAgentSpec {
        command: PathBuf::from("/nonexistent/hermes"),
        ..spec()
    };
    let error = spawn_agent(&missing, "/", None).err();

    assert!(matches!(error, Some(AdapterError::BinaryNotFound(_))));
}
