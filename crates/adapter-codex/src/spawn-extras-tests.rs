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
        let argv = app_server_argv(app_server_args(subagents), &spawn(Some("chat-1"), false));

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
fn with_tools_on_the_url_is_in_argv_and_the_token_only_in_the_environment() {
    let tools = spawn(Some("chat-1"), true);
    let argv = app_server_argv(app_server_args(Subagents::On), &tools);
    let command = app_server_command(Path::new("codex"), "/", &argv, &tools);
    let env = envs(&command);

    assert!(argv.contains(&"mcp_servers.markhor.url=\"http://127.0.0.1:4455/mcp\"".to_owned()));
    assert!(
        argv.contains(&"mcp_servers.markhor.bearer_token_env_var=\"MARKHOR_MCP_TOKEN\"".to_owned())
    );
    assert!(argv.iter().all(|arg| !arg.contains("zmcp_secret-token")));
    assert!(env.contains(&(
        OsString::from("MARKHOR_MCP_TOKEN"),
        Some(OsString::from("zmcp_secret-token"))
    )));
}

#[test]
fn with_tools_on_commands_get_an_empty_token_and_the_users_own_policy_is_left_alone() {
    let on = app_server_argv(app_server_args(Subagents::On), &spawn(None, true));
    let off = app_server_argv(app_server_args(Subagents::On), &spawn(None, false));
    let leaf = "shell_environment_policy.set.MARKHOR_MCP_TOKEN=\"\"".to_owned();
    let policy: Vec<&String> = on
        .iter()
        .filter(|arg| arg.starts_with("shell_environment_policy"))
        .collect();

    assert_eq!(policy, [&leaf]);
    /* 0.146 snapshots inherited exports, token included */
    assert!(on.contains(&"features.shell_snapshot=false".to_owned()));
    assert!(!off.iter().any(|arg| arg.contains("shell_snapshot")));
    assert!(
        !off.iter()
            .any(|arg| arg.contains("shell_environment_policy"))
    );
}

#[test]
fn the_tool_timeout_outlasts_the_longest_wait_the_server_allows() {
    let on = app_server_argv(app_server_args(Subagents::On), &spawn(None, true));
    let off = app_server_argv(app_server_args(Subagents::On), &spawn(None, false));
    let key = "mcp_servers.markhor.tool_timeout_sec=";
    let seconds: u64 = on
        .iter()
        .find_map(|arg| arg.strip_prefix(key))
        .expect("a timeout is set")
        .parse()
        .unwrap();

    /* wait_for_turn allows 1800 seconds */
    assert!(seconds > 1_800);
    assert!(!off.iter().any(|arg| arg.contains("tool_timeout_sec")));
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
        app_server_argv(app_server_args(Subagents::On), &account),
        app_server_argv(app_server_args(Subagents::On), &TurnSpawn::default())
    );
}
