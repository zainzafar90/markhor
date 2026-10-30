use markhor_contract::agent_cli::SignInState;
use markhor_contract::harness::Harness;

use super::check_sign_in;
use crate::agent_cli::spec::spec_of;
use crate::agent_cli::test_rig::Fakes;

/* only the provider radius is ready */
const LISTS_RADIUS: &str = r#"case "$*" in
"--list-models") printf 'provider model\nradius a\n';;
*"--provider radius") echo '{"status":"ready"}';;
*) echo '{"status":"not_ready"}';;
esac"#;

const LISTS_NOTHING: &str = r#"case "$*" in
"--list-models") exit 1;;
*"--provider radius") echo '{"status":"ready"}';;
*) echo '{"status":"not_ready"}';;
esac"#;

async fn state(body: &str) -> SignInState {
    let fakes = Fakes::new();
    let binary = fakes.install("pi", body);
    let spec = spec_of(Harness::Pi).unwrap();

    check_sign_in(spec, &fakes.config(), &binary, &[])
        .await
        .state
}

#[tokio::test]
async fn a_provider_outside_the_fixed_list_reads_signed_in() {
    assert_eq!(state(LISTS_RADIUS).await, SignInState::SignedIn);
}

#[tokio::test]
async fn a_failed_listing_leaves_only_the_fixed_list() {
    assert_eq!(state(LISTS_NOTHING).await, SignInState::SignedOut);
}
