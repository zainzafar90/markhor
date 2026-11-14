#![allow(clippy::unwrap_used)]

use std::ffi::OsString;

use markhor_contract::agent_mcp::{McpAttach, McpToken};
use markhor_contract::chat_settings::Subagents;

use super::*;
use crate::launch::app_server_args;

fn spawn(origin: Option<&str>, tools: bool) -> TurnSpawn {
    TurnSpawn {
        origin: origin.map(str::to_owned),
        mcp: tools.then(|| McpAttach {
            url: "http://127.0.0.1:4455/mcp".to_owned(),
            token: McpToken::new("zmcp_secret-token".to_owned()),
            read_only_tools: vec!["whoami".to_owned()],
            own_mcp: false,
        }),
        ..TurnSpawn::default()
    }
}

type Envs = Vec<(OsString, Option<OsString>)>;

fn envs(command: &Command) -> Envs {
    command
        .as_std()
        .get_envs()
        .map(|(key, value)| (key.to_owned(), value.map(OsString::from)))
        .collect()
}

#[test]
fn with_tools_off_the_argv_is_the_old_one_and_the_env_gains_only_the_origin_marker() {
    for subagents in [Subagents::On, Subagents::Off] {
        let old: Vec<String> = app_server_args(subagents)
            .iter()
            .chain(&["-c", "notify=[]"])
            .map(|arg| (*arg).to_owned())
            .collect();
        let argv = app_server_argv(app_server_args(subagents));

        assert_eq!(argv, old);
    }

    let none: [&str; 0] = [];
    let plain = app_server_command(Path::new("codex"), "/", &none, &spawn(None, false));
    let marked = app_server_command(
        Path::new("codex"),
        "/",
        &none,
        &spawn(Some("chat-1"), false),
    );

    assert!(envs(&plain).is_empty());
    assert_eq!(
        envs(&marked),
        [(
            OsString::from("MARKHOR_ORIGIN"),
            Some(OsString::from("chat-1"))
        )]
    );
}

#[test]
fn with_tools_on_neither_argv_nor_the_environment_carry_the_url_or_token() {
    let tools = spawn(Some("chat-1"), true);
    let argv = app_server_argv(app_server_args(Subagents::On));
    let command = app_server_command(Path::new("codex"), "/", &argv, &tools);
    let env = envs(&command);

    /* both ride the thread config on stdin */
    assert!(argv.iter().all(|arg| !arg.contains("zmcp_secret-token")));
    assert!(argv.iter().all(|arg| !arg.contains("127.0.0.1:4455")));
    assert!(env.iter().all(|(key, _)| key != "MARKHOR_MCP_TOKEN"));
    assert!(env.iter().all(|(_, value)| {
        value
            .as_ref()
            .is_none_or(|value| !value.to_string_lossy().contains("zmcp_secret-token"))
    }));
}

#[test]
fn the_argv_leaves_the_users_shell_policy_and_snapshots_alone() {
    let argv = app_server_argv(app_server_args(Subagents::On));

    assert!(
        !argv
            .iter()
            .any(|arg| arg.contains("shell_environment_policy"))
    );
    assert!(!argv.iter().any(|arg| arg.contains("shell_snapshot")));
    assert!(!argv.iter().any(|arg| arg.contains("mcp_servers")));
}

#[test]
fn an_account_folder_adds_only_codex_home_to_the_environment() {
    let none: [&str; 0] = [];
    let account = TurnSpawn {
        config_dir: Some("/accounts/personal".into()),
        ..TurnSpawn::default()
    };
    let plain = app_server_command(Path::new("codex"), "/", &none, &TurnSpawn::default());
    let with_account = app_server_command(Path::new("codex"), "/", &none, &account);

    assert!(envs(&plain).is_empty());
    assert_eq!(
        envs(&with_account),
        [(
            OsString::from("CODEX_HOME"),
            Some(OsString::from("/accounts/personal"))
        )]
    );
    assert_eq!(
        app_server_argv(app_server_args(Subagents::On)),
        app_server_argv(app_server_args(Subagents::On))
    );
}
