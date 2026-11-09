use std::time::Duration;

use markhor_contract::event::Event;
use serde_json::Value;

use crate::support::accounts::{accounts, added, start, start_with};
use crate::support::flow::journal;

const SLOW_CLAUDE: &str = r#"case "$1" in
--version) echo '2.1.310 (Claude Code)';;
auth) sleep 1; echo '{"loggedIn":false}';;
esac"#;

/* journal once background sign-in probes finish */
pub async fn accounts_changed_journal() -> Vec<Value> {
    let dir = tempfile::tempdir().unwrap();
    let world = start(dir.path());
    let client = world.server.client();

    added(&client, "claude", "One").await;
    world.server.crash();

    let again = start_with(dir.path(), world.claude.clone(), world.codex.clone());

    again.cli.install("claude", SLOW_CLAUDE);

    let client = again.server.client();

    accounts(&client, false).await;

    for _ in 0..100 {
        let events = journal(&client).await;

        if events
            .iter()
            .any(|envelope| matches!(envelope.event, Event::AccountsChanged {}))
        {
            again.server.stop();

            return events
                .iter()
                .map(|event| serde_json::to_value(event).unwrap())
                .collect();
        }

        tokio::time::sleep(Duration::from_millis(100)).await;
    }

    panic!("probes never journaled accounts.changed");
}
