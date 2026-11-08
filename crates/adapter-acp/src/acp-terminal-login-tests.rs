use std::path::PathBuf;

use serde_json::json;

use super::*;
use crate::acp_init::parse_init;
use markhor_contract::acp_agent::AcpAgentId;

fn methods(list: serde_json::Value) -> Vec<AuthMethod> {
    let init = json!({ "protocolVersion": 1, "agentInfo": { "name": "a" }, "authMethods": list });

    parse_init(&init).unwrap().auth_methods
}

fn spec() -> AcpAgentSpec {
    AcpAgentSpec {
        id: AcpAgentId::parse("devin").unwrap(),
        label: "Devin".to_owned(),
        command: PathBuf::from("/opt/devin"),
        args: vec!["--acp".to_owned()],
        env_allow: vec!["DEVIN_HOME".to_owned()],
    }
}

#[test]
fn the_first_terminal_method_or_the_named_one_is_picked() {
    let list = methods(json!([
        { "id": "key", "name": "Key" },
        { "id": "a", "name": "A", "type": "terminal", "args": ["login"], "env": { "FORCE_TTY": "1" } },
        { "id": "b", "name": "B", "type": "terminal", "args": ["other"] },
    ]));
    let first = pick_login(&list, None).unwrap();

    assert_eq!(first.method_id, "a");
    assert_eq!(first.args, ["login"]);
    assert_eq!(first.env, [("FORCE_TTY".to_owned(), "1".to_owned())]);
    assert_eq!(pick_login(&list, Some("b")).unwrap().method_id, "b");
}

#[test]
fn a_method_that_is_not_a_terminal_one_is_refused() {
    let list = methods(json!([{ "id": "key", "name": "Key" }]));

    assert!(pick_login(&list, None).is_err());
    assert!(pick_login(&list, Some("key")).is_err());
    assert!(pick_login(&list, Some("missing")).is_err());
}

#[test]
fn a_method_env_that_could_hijack_the_launch_is_refused() {
    for env in [
        json!({ "MARKHOR_TOKEN": "x" }),
        json!({ "LD_PRELOAD": "/x.so" }),
        json!({ "DYLD_INSERT_LIBRARIES": "/x" }),
        json!({ "1BAD": "x" }),
        json!({ "OK": 5 }),
        json!({ "OK": "a\u{0}b" }),
    ] {
        let list = methods(json!([{ "id": "a", "name": "A", "type": "terminal", "env": env }]));

        assert!(pick_login(&list, None).is_err(), "{env}");
    }
}

#[test]
fn the_command_is_the_agent_spec_then_the_method_with_a_narrow_environment() {
    let login = TerminalLogin {
        method_id: "a".to_owned(),
        args: vec!["login".to_owned()],
        env: vec![("HOME".to_owned(), "/override".to_owned())],
    };
    let command = terminal_command(&spec(), &login, |name| match name {
        "HOME" | "DEVIN_HOME" | "AWS_SECRET_ACCESS_KEY" => Some(format!("v-{name}")),
        _ => None,
    });

    assert_eq!(command.program, PathBuf::from("/opt/devin"));
    assert_eq!(command.args, ["--acp", "login"]);
    assert!(
        command
            .env
            .contains(&("HOME".to_owned(), "/override".to_owned()))
    );
    assert!(
        command
            .env
            .contains(&("DEVIN_HOME".to_owned(), "v-DEVIN_HOME".to_owned()))
    );
    assert!(
        !command
            .env
            .iter()
            .any(|(name, _)| name == "AWS_SECRET_ACCESS_KEY")
    );
    assert_eq!(
        command
            .env
            .iter()
            .filter(|(name, _)| name == "HOME")
            .count(),
        1
    );
}
