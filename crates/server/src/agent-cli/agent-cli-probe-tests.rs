use markhor_contract::agent_cli::{AgentCliStatus, SignInState};
use markhor_contract::harness::Harness;

use super::probe_agent;
use crate::agent_cli::spec::spec_of;
use crate::agent_cli::test_rig::{Fakes, claude_body, codex_body};

async fn probe(fakes: &Fakes, harness: Harness) -> markhor_contract::agent_cli::AgentCliView {
    let spec = spec_of(harness).unwrap();

    probe_agent(
        spec,
        &fakes.config(),
        true,
        "2026-10-26T00:00:00.000Z".to_owned(),
    )
    .await
}

#[tokio::test]
async fn a_signed_in_current_cli_is_ready_with_its_path_version_and_account() {
    let fakes = Fakes::new();
    let path = fakes.install(
        "claude",
        &claude_body("2.1.310", r#"{"loggedIn":true,"email":"z@example.com"}"#),
    );
    let view = probe(&fakes, Harness::Claude).await;

    assert_eq!(view.status, AgentCliStatus::Ready);
    assert_eq!(view.binary_path, Some(path.display().to_string()));
    assert_eq!(view.version.as_deref(), Some("2.1.310"));
    assert_eq!(view.account.as_deref(), Some("z@example.com"));
    assert_eq!(view.fix, None);
    assert_eq!(view.update_command, "claude update");
}

#[tokio::test]
async fn a_missing_cli_is_not_installed_and_offers_the_install_line() {
    let fakes = Fakes::new();
    let view = probe(&fakes, Harness::Codex).await;

    assert_eq!(view.status, AgentCliStatus::NotInstalled);
    assert_eq!(view.binary_path, None);
    assert_eq!(
        view.install_command.as_deref(),
        Some("npm install -g @openai/codex")
    );
}

#[tokio::test]
async fn a_cli_older_than_the_adapter_minimum_is_too_old_with_its_upgrade_hint() {
    let fakes = Fakes::new();

    fakes.install("codex", &codex_body("0.120.3", "Logged in using ChatGPT"));

    let view = probe(&fakes, Harness::Codex).await;

    assert_eq!(view.status, AgentCliStatus::TooOld);
    assert_eq!(view.sign_in, SignInState::Unknown);
    assert!(
        view.fix
            .unwrap()
            .contains("npm install -g @openai/codex@latest")
    );
}

#[tokio::test]
async fn a_signed_out_cli_says_how_to_sign_in() {
    let fakes = Fakes::new();

    fakes.install("claude", &claude_body("2.1.310", r#"{"loggedIn":false}"#));

    let view = probe(&fakes, Harness::Claude).await;

    assert_eq!(view.status, AgentCliStatus::SignedOut);
    assert_eq!(view.fix.as_deref(), Some("Sign in with claude auth login."));
}

#[tokio::test]
async fn a_status_reply_in_an_unknown_shape_is_unknown_never_ready() {
    let fakes = Fakes::new();

    fakes.install(
        "claude",
        &claude_body("2.1.310", "welcome to the new status screen"),
    );

    let view = probe(&fakes, Harness::Claude).await;

    assert_eq!(view.status, AgentCliStatus::Unknown);
    assert_eq!(view.sign_in, SignInState::Unknown);
}

#[tokio::test]
async fn a_version_that_will_not_print_is_unknown_with_the_reason() {
    let fakes = Fakes::new();

    fakes.install("claude", "echo nothing useful");

    let view = probe(&fakes, Harness::Claude).await;

    assert_eq!(view.status, AgentCliStatus::Unknown);
    assert!(
        view.fix.clone().unwrap().contains("printed no version"),
        "{:?}",
        view.fix
    );
}

#[tokio::test]
async fn a_status_command_past_the_limit_is_unknown_and_does_not_hold_the_page() {
    let fakes = Fakes::new();
    let body = "case \"$1\" in\n--version) echo '2.1.310';;\nauth) sleep 30;;\nesac";

    fakes.install("claude", body);

    let mut config = fakes.config();

    config.probe_limit = std::time::Duration::from_millis(300);

    let started = std::time::Instant::now();
    let spec = spec_of(Harness::Claude).unwrap();
    let view = super::probe_agent(spec, &config, true, String::new()).await;

    assert_eq!(view.status, AgentCliStatus::Unknown);
    assert!(started.elapsed() < std::time::Duration::from_secs(8));
}

#[tokio::test]
async fn no_raw_cli_output_reaches_the_view() {
    let fakes = Fakes::new();
    let auth =
        r#"{"loggedIn":true,"email":"z@example.com","token":"sk-live-0123456789abcdefghij"}"#;

    fakes.install("claude", &claude_body("2.1.310", auth));

    let json = serde_json::to_string(&probe(&fakes, Harness::Claude).await).unwrap();

    assert!(!json.contains("sk-live"), "{json}");
    assert!(!json.contains("token"), "{json}");
}
