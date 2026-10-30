use markhor_contract::agent_cli::SignInState;
use markhor_contract::harness::Harness;

use super::check_sign_in;
use crate::agent_cli::spec::spec_of;
use crate::agent_cli::test_rig::Fakes;

/* only the provider radius is ready */
const BODY: &str = r#"case "$*" in
*"--provider radius") echo '{"status":"ready"}';;
*) echo '{"status":"not_ready"}';;
esac"#;

async fn state(auth: Option<&str>) -> SignInState {
    let fakes = Fakes::new();
    let folder = tempfile::tempdir().unwrap();
    let binary = fakes.install("pi", BODY);
    let spec = spec_of(Harness::Pi).unwrap();

    if let Some(text) = auth {
        std::fs::write(folder.path().join("auth.json"), text).unwrap();
    }

    let env = [("PI_CODING_AGENT_DIR", folder.path())];

    check_sign_in(spec, &fakes.config(), &binary, &env)
        .await
        .state
}

#[tokio::test]
async fn a_provider_only_in_auth_json_reads_signed_in() {
    assert_eq!(
        state(Some(r#"{"radius":{"x":1}}"#)).await,
        SignInState::SignedIn
    );
}

#[tokio::test]
async fn without_the_file_only_the_fixed_list_is_checked() {
    assert_eq!(state(None).await, SignInState::SignedOut);
}
