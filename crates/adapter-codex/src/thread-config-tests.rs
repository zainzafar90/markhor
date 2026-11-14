#![allow(clippy::unwrap_used)]

use markhor_contract::adapter::TurnRequest;
use markhor_contract::agent_controls::{PermissionMode, PlanMode, TurnControls};
use markhor_contract::agent_mcp::{McpAttach, McpToken, TurnSpawn};
use markhor_contract::chat_settings::Subagents;
use markhor_contract::ids::{ConversationId, NativeSessionId, RunId};
use serde_json::{Value, json};

use super::thread_config;
use crate::wire::thread_line;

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

fn request(resume: bool, spawn: TurnSpawn) -> TurnRequest {
    TurnRequest {
        run_id: RunId::new_v7(),
        conversation_id: ConversationId::new_v7(),
        keep_warm: false,
        cut: None,
        spawn,
        cwd: "/".into(),
        text: "hi".into(),
        images: Vec::new(),
        model: None,
        native_session_id: NativeSessionId(uuid::Uuid::now_v7().to_string()),
        resume,
        references: Vec::new(),
        subagents: Subagents::On,
        controls: TurnControls {
            permission_mode: PermissionMode::Ask,
            plan: PlanMode::Off,
            effort: None,
            options: Default::default(),
        },
    }
}

fn params_of(line: &str) -> Value {
    serde_json::from_str::<Value>(line).unwrap()["params"].clone()
}

#[test]
fn an_agent_with_no_tools_and_no_origin_gets_no_config() {
    assert!(thread_config(&spawn(None, false)).is_none());
}

#[test]
fn the_server_entry_carries_the_url_header_and_a_wait_proof_timeout() {
    let config = thread_config(&spawn(None, true)).unwrap();
    let server = &config["mcp_servers.markhor"];

    assert_eq!(server["url"], "http://127.0.0.1:4455/mcp");
    assert_eq!(
        server["http_headers"],
        json!({ "Authorization": "Bearer zmcp_secret-token" })
    );
    /* wait_for_turn allows 1800 seconds */
    assert!(server["tool_timeout_sec"].as_u64().unwrap() > 1_800);
    assert!(server.get("bearer_token_env_var").is_none());
}

#[test]
fn the_origin_marker_rides_the_shell_environment_policy() {
    let config = thread_config(&spawn(Some("chat-1"), false)).unwrap();

    assert_eq!(
        config["shell_environment_policy.set.MARKHOR_ORIGIN"],
        "chat-1"
    );
    assert!(config.get("mcp_servers.markhor").is_none());
}

#[test]
fn start_resume_and_fork_all_carry_the_config() {
    let tools = spawn(Some("chat-1"), true);
    let mut fork = request(true, tools.clone());

    fork.cut = Some(markhor_contract::adapter::SessionCut {
        drops_run: None,
        keep_until: Some("turn-0".into()),
        new_session_id: NativeSessionId("new".into()),
        single: false,
    });

    for turn in [request(false, tools.clone()), request(true, tools), fork] {
        let params = params_of(&thread_line(&turn, None));

        assert_eq!(
            params["config"]["mcp_servers.markhor"]["url"],
            "http://127.0.0.1:4455/mcp"
        );
        assert_eq!(
            params["config"]["shell_environment_policy.set.MARKHOR_ORIGIN"],
            "chat-1"
        );
    }
}

#[test]
fn a_thread_without_tools_or_origin_sends_no_config_key() {
    let params = params_of(&thread_line(&request(false, spawn(None, false)), None));

    assert!(params.get("config").is_none());
}

/* T3's recorded thread/start config, extra tool keys dropped */
const T3_RECORDED: &str = include_str!("../tests/fixtures/t3/thread-start-config.json");

fn keys(value: &Value) -> Vec<&String> {
    value.as_object().unwrap().keys().collect()
}

fn scheme(value: &Value) -> &str {
    let header = value["http_headers"]["Authorization"].as_str().unwrap();

    header.split(' ').next().unwrap()
}

#[test]
fn our_config_uses_the_dotted_keys_and_header_shape_t3_recorded() {
    let recorded: Value = serde_json::from_str(T3_RECORDED).unwrap();
    let theirs = &recorded["config"];
    let ours = thread_config(&spawn(Some("chat-1"), true)).unwrap();
    let their_server = &theirs["mcp_servers.t3-code"];
    let our_server = &ours["mcp_servers.markhor"];

    for key in keys(our_server) {
        assert!(their_server.get(key).is_some(), "T3 never sent {key}");
    }

    assert_eq!(scheme(our_server), scheme(their_server));

    for config in [theirs, &ours] {
        let marked = keys(config)
            .iter()
            .any(|key| key.starts_with("shell_environment_policy.set."));

        assert!(marked);
    }
}
