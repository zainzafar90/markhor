#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_contract::agent_cli::SignInState;
use support::accounts::{World, accounts, accounts_settled, added, start, start_with};

/* every probe takes a second */
const SLOW_CLAUDE: &str = r#"case "$1" in
--version) echo '2.1.310 (Claude Code)';;
auth) sleep 1; echo '{"loggedIn":false}';;
esac"#;

fn probe_count(world: &World) -> usize {
    world
        .cli
        .calls()
        .iter()
        .filter(|call| call.starts_with("auth"))
        .count()
}

#[tokio::test]
async fn the_first_list_returns_at_once_and_the_probes_fill_in_after_in_parallel() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();

    added(&client, "claude", "One").await;
    added(&client, "claude", "Two").await;
    world.server.crash();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());

    again.cli.install("claude", SLOW_CLAUDE);

    let client = again.server.client();
    let started = Instant::now();
    let first = accounts(&client, false).await;

    assert!(started.elapsed() < Duration::from_millis(500));
    assert_eq!(first.accounts.len(), 2);
    assert!(
        first
            .accounts
            .iter()
            .all(|account| account.sign_in == SignInState::Unknown)
    );

    tokio::time::sleep(Duration::from_millis(2_500)).await;

    let filled = accounts(&client, false).await;

    assert!(
        filled
            .accounts
            .iter()
            .all(|account| account.sign_in == SignInState::SignedOut)
    );
    again.server.stop();
}

#[tokio::test]
async fn a_second_list_while_probes_run_does_not_start_them_again() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();

    added(&client, "claude", "One").await;
    world.server.crash();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());

    again.cli.install("claude", SLOW_CLAUDE);

    let client = again.server.client();

    let before = probe_count(&again);

    accounts(&client, false).await;
    accounts(&client, false).await;
    tokio::time::sleep(Duration::from_millis(2_000)).await;

    assert_eq!(probe_count(&again) - before, 1);
    again.server.stop();
}

#[tokio::test]
async fn a_settled_list_waits_for_the_probes_and_returns_their_answers() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();

    added(&client, "claude", "One").await;
    world.server.crash();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());

    again.cli.install("claude", SLOW_CLAUDE);

    let client = again.server.client();
    let before = probe_count(&again);
    let first = accounts(&client, false).await;

    assert!(
        first
            .accounts
            .iter()
            .all(|account| account.sign_in == SignInState::Unknown)
    );

    let settled = accounts_settled(&client).await;

    assert!(
        settled
            .accounts
            .iter()
            .all(|account| account.sign_in == SignInState::SignedOut)
    );
    assert_eq!(probe_count(&again) - before, 1);
    again.server.stop();
}
