#![allow(clippy::unwrap_used)]

use std::ffi::OsString;
use std::path::Path;

use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::agent_mcp::{McpAttach, McpToken};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};

use super::*;
use crate::launch::turn_command;
use crate::reference::ReferenceGuard;

pub(crate) fn request(spawn: TurnSpawn) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        cwd: "/tmp".to_owned(),
        text: "hi".to_owned(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        resume: false,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
        keep_warm: false,
        cut: None,
        spawn,
    }
}

pub(crate) type Shape = (Vec<OsString>, Vec<(OsString, Option<OsString>)>);

pub(crate) fn shape(request: &TurnRequest, config: Option<&McpConfigFile>) -> Shape {
    let guard = ReferenceGuard::default();
    let command = turn_command(Path::new("claude"), request, &guard, None, config);
    let std = command.as_std();
    let args = std.get_args().map(OsString::from).collect();
    let envs = std
        .get_envs()
        .map(|(key, value)| (key.to_owned(), value.map(OsString::from)))
        .collect();

    (args, envs)
}

pub(crate) fn attach() -> McpAttach {
    McpAttach {
        url: "http://127.0.0.1:4455/mcp".to_owned(),
        token: McpToken::new("zmcp_secret-token".to_owned()),
        read_only_tools: vec!["whoami".to_owned()],
        own_mcp: false,
    }
}

#[test]
fn with_tools_off_the_args_and_env_are_the_old_ones_plus_only_the_origin_marker() {
    let base = request(TurnSpawn::default());
    let marked = TurnRequest {
        spawn: TurnSpawn {
            origin: Some("chat-1".to_owned()),
            mcp: None,
            ..TurnSpawn::default()
        },
        ..base.clone()
    };
    let before = shape(&base, None);
    let after = shape(&marked, None);
    let extra: Vec<_> = after
        .1
        .iter()
        .filter(|entry| !before.1.contains(entry))
        .collect();

    assert_eq!(before.0, after.0);
    assert_eq!(
        extra,
        [&(
            OsString::from("MARKHOR_ORIGIN"),
            Some(OsString::from("chat-1"))
        )]
    );
    assert_eq!(after.1.len(), before.1.len() + 1);
}

#[test]
fn with_tools_on_the_token_is_in_the_file_and_never_on_the_command_line_or_env() {
    let config = McpConfigFile::write(&attach()).unwrap();
    let spawn = TurnSpawn {
        origin: Some("chat-1".to_owned()),
        mcp: Some(attach()),
        ..TurnSpawn::default()
    };
    let (args, envs) = shape(&request(spawn), Some(&config));
    let everything: Vec<String> = args
        .iter()
        .chain(envs.iter().flat_map(|(_, value)| value))
        .map(|text| text.to_string_lossy().into_owned())
        .collect();

    assert!(args.contains(&OsString::from("--mcp-config")));
    assert!(
        everything
            .iter()
            .all(|text| !text.contains("zmcp_secret-token"))
    );
    assert!(
        std::fs::read_to_string(config.path())
            .unwrap()
            .contains("zmcp_secret-token")
    );
}

#[test]
fn an_account_folder_adds_only_its_config_variable_to_the_default_spawn() {
    let base = request(TurnSpawn::default());
    let account = TurnRequest {
        spawn: TurnSpawn {
            config_dir: Some("/accounts/work".into()),
            ..TurnSpawn::default()
        },
        ..base.clone()
    };
    let before = shape(&base, None);
    let after = shape(&account, None);
    let extra: Vec<_> = after
        .1
        .iter()
        .filter(|entry| !before.1.contains(entry))
        .collect();

    assert_eq!(before.0, after.0);
    assert_eq!(
        extra,
        [&(
            OsString::from("CLAUDE_CONFIG_DIR"),
            Some(OsString::from("/accounts/work"))
        )]
    );
    assert_eq!(after.1.len(), before.1.len() + 1);
}

#[test]
fn the_default_spawn_never_sets_the_config_variable() {
    let (_, envs) = shape(&request(TurnSpawn::default()), None);

    assert!(
        envs.iter()
            .all(|(key, _)| key != &OsString::from("CLAUDE_CONFIG_DIR"))
    );
}

#[test]
fn every_host_session_marker_is_removed_before_the_spawn() {
    let (_, envs) = shape(&request(TurnSpawn::default()), None);
    let removed: Vec<_> = envs
        .iter()
        .filter(|(_, value)| value.is_none())
        .map(|(key, _)| key.to_string_lossy().into_owned())
        .collect();

    for marker in [
        "CLAUDECODE",
        "CLAUDE_CODE_ENTRYPOINT",
        "CLAUDE_CODE_SSE_PORT",
        "CLAUDE_CODE_SESSION_ID",
        "CLAUDE_CODE_HOST_SESSION_ID",
        "CLAUDE_CODE_CHILD_SESSION",
        "CLAUDE_CODE_SESSION_ATTENDED",
        "CLAUDE_CODE_MESSAGING_SOCKET",
        "CLAUDE_CODE_MESSAGING_TOKEN",
        "CLAUDE_CODE_EXECPATH",
        "CLAUDE_CODE_DESKTOP_APP_VERSION",
        "CLAUDE_EFFORT",
        "CLAUDE_PID",
        "CLAUDE_AGENT_SDK_VERSION",
    ] {
        assert!(removed.iter().any(|name| name == marker), "{marker}");
    }
}
