#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::agent_cli::{AgentCliStatus, SignInState};
use markhor_contract::harness::Harness;
use markhor_contract::reply::{ErrorCode, ErrorReply};

use support::agent_cli::{Fakes, SIGNED_IN, claude, fake, list, server, view};

const CODEX_OLD: &str = "case \"$1\" in\n--version) echo 'codex-cli 0.120.3';;\nlogin) echo 'Logged in using ChatGPT';;\nesac";
const OPENCODE_OUT: &str = "case \"$1\" in\n--version) echo 'opencode v2.1.4';;\nauth) printf '┌  Credentials ~/x/auth.json\\n│\\n└  0 credentials\\n';;\nesac";

#[tokio::test]
async fn a_ready_a_too_old_a_signed_out_and_a_missing_cli_each_show_their_status_and_fix() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());

    fakes.install("claude", &claude("2.1.310", SIGNED_IN, "true"));
    fakes.install("codex", CODEX_OLD);
    fakes.install("opencode", OPENCODE_OUT);

    let server = server(
        root.path(),
        &[fake(Harness::Claude), fake(Harness::Codex)],
        fakes.config(Vec::new()),
    );
    let agents = list(&server.client(), false).await;
    let claude = view(&agents, Harness::Claude);
    let codex = view(&agents, Harness::Codex);
    let opencode = view(&agents, Harness::Opencode);
    let pi = view(&agents, Harness::Pi);

    assert_eq!(claude.status, AgentCliStatus::Ready);
    assert_eq!(claude.account.as_deref(), Some("zain@example.com"));
    assert!(claude.enabled && codex.enabled && !opencode.enabled && !pi.enabled);
    assert_eq!(codex.status, AgentCliStatus::TooOld);
    assert!(codex.fix.as_deref().unwrap().contains("0.120.3"));
    assert_eq!(opencode.status, AgentCliStatus::SignedOut);
    assert_eq!(opencode.sign_in, SignInState::SignedOut);
    assert_eq!(pi.status, AgentCliStatus::NotInstalled);
    assert!(
        pi.install_command
            .as_deref()
            .unwrap()
            .contains("npm install")
    );
}

#[tokio::test]
async fn a_cli_only_in_a_usual_folder_says_it_is_not_on_the_servers_path() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let usual = root.path().join("home/.local/bin");

    std::fs::create_dir_all(&usual).unwrap();
    support::agent_cli::write_script(&usual, "pi", "echo 1.4.0");

    let server = server(
        root.path(),
        &[fake(Harness::Fake)],
        fakes.config(vec![usual.clone()]),
    );
    let agents = list(&server.client(), false).await;
    let pi = view(&agents, Harness::Pi);

    assert_eq!(pi.status, AgentCliStatus::NotInstalled);
    assert_eq!(pi.off_path_at, Some(usual.join("pi").display().to_string()));
    assert_eq!(pi.binary_path, None);
    assert!(
        pi.fix
            .as_deref()
            .unwrap()
            .contains("not on the server's PATH")
    );
    assert!(
        fakes.calls().is_empty(),
        "an off-path binary must not be run"
    );
}

#[tokio::test]
async fn opening_the_page_twice_probes_once_and_idle_probes_nothing() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());

    fakes.install("claude", &claude("2.1.310", SIGNED_IN, "true"));

    let server = server(
        root.path(),
        &[fake(Harness::Claude)],
        fakes.config(Vec::new()),
    );
    let client = server.client();

    list(&client, false).await;
    list(&client, false).await;

    assert_eq!(fakes.count("--version"), 1);

    tokio::time::sleep(Duration::from_millis(1_500)).await;

    assert_eq!(fakes.count("--version"), 1, "nothing probes on its own");

    list(&client, true).await;

    assert_eq!(fakes.count("--version"), 2, "Refresh probes again");
}

#[tokio::test]
async fn only_state_and_versions_leave_the_server_and_only_read_only_commands_ran() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());

    fakes.install("claude", &claude("2.1.310", SIGNED_IN, "true"));

    let server = server(
        root.path(),
        &[fake(Harness::Claude)],
        fakes.config(Vec::new()),
    );
    let reply = server.client().get("/v1/agents").await;

    assert!(!reply.body.contains("sk-live"), "{}", reply.body);
    assert!(!reply.body.contains("token"), "{}", reply.body);

    for call in fakes.calls() {
        let banned = [
            "export",
            "print-api-key",
            "print-bearer-token",
            "--credentials",
            "login",
        ];

        assert!(
            !banned.iter().any(|word| call.contains(word)),
            "ran a secret-printing or sign-in command: {call}"
        );
    }

    for entry in std::fs::read_dir(&server.data_dir).unwrap() {
        let path = entry.unwrap().path();

        if path.is_file() {
            let bytes = std::fs::read(&path).unwrap();

            assert!(
                !bytes.windows(7).any(|window| window == b"sk-live"),
                "status output reached {}",
                path.display()
            );
        }
    }
}

#[tokio::test]
async fn an_agent_the_page_does_not_manage_has_no_update_route() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());
    let server = server(
        root.path(),
        &[fake(Harness::Fake)],
        fakes.config(Vec::new()),
    );
    let reply = server
        .client()
        .post("/v1/agents/fake/update", &serde_json::json!({}))
        .await;

    assert_eq!(reply.status, 404, "{}", reply.body);
    assert_eq!(reply.json::<ErrorReply>().error, ErrorCode::NotFound);
}
