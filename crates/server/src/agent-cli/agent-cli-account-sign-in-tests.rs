use markhor_contract::agent_cli::SignInState;
use markhor_contract::harness::Harness;

use super::account_sign_in;
use crate::agent_cli::spec::spec_of;
use crate::agent_cli::test_rig::Fakes;

/* signed in only where the folder holds the marker */
const BODY: &str = r#"case "$1" in
--version) echo '2.1.310 (Claude Code)';;
auth) if [ -e "$CLAUDE_CONFIG_DIR/marker" ]; then echo '{"loggedIn":true,"email":"work@example.com"}'; else echo '{"loggedIn":false}'; fi;;
esac"#;

async fn state(fakes: &Fakes, folder: &std::path::Path) -> (SignInState, Option<String>) {
    let spec = spec_of(Harness::Claude).unwrap();
    let found = account_sign_in(spec, &fakes.config(), folder).await;

    (found.state, found.account)
}

#[tokio::test]
async fn the_status_check_reads_the_folder_it_is_pointed_at() {
    let fakes = Fakes::new();
    let signed_in = tempfile::tempdir().unwrap();
    let empty = tempfile::tempdir().unwrap();

    fakes.install("claude", BODY);
    std::fs::write(signed_in.path().join("marker"), "").unwrap();

    assert_eq!(
        state(&fakes, signed_in.path()).await,
        (SignInState::SignedIn, Some("work@example.com".to_owned()))
    );
    assert_eq!(
        state(&fakes, empty.path()).await,
        (SignInState::SignedOut, None)
    );
}

#[tokio::test]
async fn a_missing_cli_leaves_the_account_unknown_not_signed_out() {
    let fakes = Fakes::new();
    let folder = tempfile::tempdir().unwrap();

    assert_eq!(
        state(&fakes, folder.path()).await,
        (SignInState::Unknown, None)
    );
}

#[tokio::test]
async fn an_agent_without_a_config_variable_is_unknown_and_never_run() {
    let fakes = Fakes::new();
    let folder = tempfile::tempdir().unwrap();
    let spec = spec_of(Harness::Opencode).unwrap();

    fakes.install("opencode", "echo ran > \"$0.ran\"");

    let found = account_sign_in(spec, &fakes.config(), folder.path()).await;

    assert_eq!(found.state, SignInState::Unknown);
    assert!(!fakes.dir.path().join("opencode.ran").exists());
}
