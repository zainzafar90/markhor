#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::agent_cli::UpdateOutcome;
use markhor_contract::harness::Harness;

use support::agent_cli::{current_update, fake, finished_update, list, server, view};
use support::agent_update::{slow_success, start, world};

#[tokio::test]
async fn the_last_update_is_still_shown_after_a_restart() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();

    assert_eq!(start(&client).await.status, 202);

    let done = finished_update(&client, "codex").await;
    let dir = world.server.data_dir.clone();

    world.server.stop();

    let again = server(
        &dir,
        &[fake(Harness::Codex)],
        world.fakes.config(Vec::new()),
    );
    let agents = list(&again.client(), false).await;
    let shown = view(&agents, Harness::Codex).update.clone().unwrap();

    assert_eq!(shown.outcome, UpdateOutcome::Updated);
    assert_eq!(shown.from_version, done.from_version);
    assert_eq!(shown.to_version.as_deref(), Some("0.200.0"));
    assert_eq!(shown.started_at, done.started_at);
    assert_eq!(shown.ended_at, done.ended_at);

    let direct = current_update(&again.client(), "codex").await;

    assert_eq!(direct.outcome, UpdateOutcome::Updated);
}

#[tokio::test]
async fn only_the_newest_update_per_agent_is_kept() {
    let world = world(
        |_| "echo one >&2; exit 1".to_owned(),
        Duration::from_secs(30),
    );
    let client = world.server.client();

    for _ in 0..2 {
        assert_eq!(start(&client).await.status, 202);
        finished_update(&client, "codex").await;
    }

    let rows: i64 = support::recovery::database(&world.server.data_dir)
        .query_row("SELECT COUNT(*) FROM agent_updates", [], |row| row.get(0))
        .unwrap();

    assert_eq!(rows, 1);
}
