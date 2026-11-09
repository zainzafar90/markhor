#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::event::Event;
use support::accounts::{accounts, added, start, start_with};
use support::client::Client;
use support::flow::journal;

const SLOW_CLAUDE: &str = r#"case "$1" in
--version) echo '2.1.310 (Claude Code)';;
auth) sleep 1; echo '{"loggedIn":false}';;
esac"#;

async fn changed_count(client: &Client) -> usize {
    journal(client)
        .await
        .iter()
        .filter(|envelope| matches!(envelope.event, Event::AccountsChanged {}))
        .count()
}

#[tokio::test]
async fn finished_probes_journal_one_accounts_changed_for_other_clients() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();

    added(&client, "claude", "One").await;
    added(&client, "claude", "Two").await;
    world.server.crash();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());

    again.cli.install("claude", SLOW_CLAUDE);

    let client = again.server.client();

    accounts(&client, false).await;
    assert_eq!(changed_count(&client).await, 0);

    tokio::time::sleep(Duration::from_millis(2_500)).await;

    assert_eq!(changed_count(&client).await, 1);
    again.server.stop();
}

#[tokio::test]
async fn a_refresh_that_waits_on_every_cli_journals_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();

    added(&client, "claude", "One").await;
    accounts(&client, true).await;

    assert_eq!(changed_count(&client).await, 0);
    world.server.stop();
}
