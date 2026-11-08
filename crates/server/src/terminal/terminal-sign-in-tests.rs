use std::ffi::OsString;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;

use markhor_adapter_acp::AcpAgentSpec;
use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::ids::TerminalId;
use tokio::sync::watch;

use super::*;
use crate::terminal::config::TerminalConfig;
use crate::terminal::test_rig::output_has;

const AGENT: &str = r#"#!/usr/bin/env python3
import json, os, sys
if "login" in sys.argv:
    print("LOGIN-RAN force=" + os.environ.get("FORCE_TTY", "") + " args=" + " ".join(sys.argv[1:]), flush=True)
    sys.exit(0)
methods = json.loads(os.environ.get("STUB_METHODS", "[]"))
for line in sys.stdin:
    m = json.loads(line)
    if m.get("method") == "initialize":
        print(json.dumps({"jsonrpc": "2.0", "id": m["id"], "result": {
            "protocolVersion": 1, "agentInfo": {"name": "stub"}, "authMethods": methods}}), flush=True)
"#;

const TERMINAL_METHOD: &str =
    r#"[{"id":"login","name":"Login","type":"terminal","args":["login"],"env":{"FORCE_TTY":"1"}}]"#;

struct World {
    terminals: Terminals,
    store: Store,
    dir: tempfile::TempDir,
    _stop: watch::Sender<bool>,
}

async fn world() -> World {
    let dir = tempfile::tempdir().unwrap();
    let store = Store::open(&dir.path().join("markhor.db")).await.unwrap();
    let (_stop, shutdown) = watch::channel(false);
    let config = TerminalConfig {
        shell: "/bin/sh".into(),
        env: vec![(OsString::from("PATH"), OsString::from("/usr/bin:/bin"))],
        public_bind: false,
    };

    World {
        terminals: Terminals::new(store.clone(), shutdown, config),
        store,
        dir,
        _stop,
    }
}

fn stub(dir: &Path, methods: &str) -> AcpAgentSpec {
    let body = dir.join("stub-agent.py");
    let script = dir.join("stub-agent");
    let wrapper = format!(
        "#!/bin/sh\nSTUB_METHODS='{methods}' exec python3 '{}' \"$@\"\n",
        body.display()
    );

    std::fs::write(&body, AGENT).unwrap();
    std::fs::write(&script, wrapper).unwrap();
    std::fs::set_permissions(&script, std::fs::Permissions::from_mode(0o755)).unwrap();

    AcpAgentSpec {
        id: AcpAgentId::parse("devin").unwrap(),
        label: "Devin".to_owned(),
        command: script,
        args: Vec::new(),
        env_allow: Vec::new(),
    }
}

fn body(id: TerminalId) -> OpenSignInTerminal {
    OpenSignInTerminal {
        terminal_id: id,
        method_id: None,
        cols: 80,
        rows: 24,
    }
}

#[tokio::test]
async fn the_agents_login_command_runs_in_a_terminal_that_belongs_to_no_chat() {
    let world = world().await;
    let spec = stub(world.dir.path(), TERMINAL_METHOD);
    let id = TerminalId::new_v7();
    let opened = open_sign_in_terminal(
        &world.terminals,
        &world.store,
        &spec,
        world.dir.path(),
        ("test", body(id)),
    )
    .await
    .unwrap();

    assert_eq!(opened.info.conversation_id, sign_in_chat());

    let session = world.terminals.get(id).unwrap();

    output_has(&session, "LOGIN-RAN force=1 args=login").await;
}

#[tokio::test]
async fn an_agent_with_no_terminal_method_opens_nothing() {
    let world = world().await;
    let spec = stub(world.dir.path(), "[]");
    let id = TerminalId::new_v7();
    let refused = open_sign_in_terminal(
        &world.terminals,
        &world.store,
        &spec,
        world.dir.path(),
        ("test", body(id)),
    )
    .await;

    assert!(refused.is_err());
    assert!(world.terminals.get(id).is_none());
}

#[tokio::test]
async fn a_screen_size_outside_the_limits_is_refused_before_anything_starts() {
    let world = world().await;
    let spec = stub(world.dir.path(), TERMINAL_METHOD);
    let id = TerminalId::new_v7();
    let tall = OpenSignInTerminal {
        rows: 0,
        ..body(id)
    };

    assert!(
        open_sign_in_terminal(
            &world.terminals,
            &world.store,
            &spec,
            world.dir.path(),
            ("test", tall)
        )
        .await
        .is_err()
    );
}
