#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::agent_cli::{AgentCliStatus, SignInState};
use markhor_contract::harness::Harness;

use support::agent_cli::{Fakes, fake, list, server, view};

const CURSOR_IN: &str =
    "case \"$1\" in\n--version) echo '2025.09.12-4852336';;\nstatus) echo '✓ Logged in';;\nesac";
const CURSOR_OUT: &str = "case \"$1\" in\n--version) echo '2025.09.12-4852336';;\nstatus) echo '✗ Not logged in';;\nesac";

#[tokio::test]
async fn cursor_reads_its_status_line_and_a_signed_out_one_names_the_login_command() {
    for (script, status, sign_in) in [
        (CURSOR_IN, AgentCliStatus::Ready, SignInState::SignedIn),
        (
            CURSOR_OUT,
            AgentCliStatus::SignedOut,
            SignInState::SignedOut,
        ),
    ] {
        let root = tempfile::tempdir().unwrap();
        let fakes = Fakes::new(root.path());

        fakes.install("cursor-agent", script);

        let server = server(
            root.path(),
            &[fake(Harness::Fake)],
            fakes.config(Vec::new()),
        );
        let agents = list(&server.client(), false).await;
        let cursor = view(&agents, Harness::Cursor);

        assert_eq!((cursor.status, cursor.sign_in), (status, sign_in));
        assert!(!cursor.enabled);
        assert_eq!(cursor.login_command, "cursor-agent login");
        assert_eq!(cursor.update_command, "cursor-agent update");
        assert_eq!(cursor.minimum_version, "2025.9.12");
    }
}

#[tokio::test]
async fn cursor_installed_as_agent_is_found_and_run() {
    let root = tempfile::tempdir().unwrap();
    let fakes = Fakes::new(root.path());

    fakes.install("agent", CURSOR_IN);

    let server = server(
        root.path(),
        &[fake(Harness::Fake)],
        fakes.config(Vec::new()),
    );
    let agents = list(&server.client(), false).await;

    assert_eq!(view(&agents, Harness::Cursor).status, AgentCliStatus::Ready);
}
