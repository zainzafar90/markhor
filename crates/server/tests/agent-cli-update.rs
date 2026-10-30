#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::{Duration, Instant};

use markhor_contract::agent_cli::{AgentUpdateReply, UpdateOutcome};
use markhor_contract::harness::Harness;

use support::agent_cli::{current_update, finished_update, list, view};
use support::agent_update::{held_success, start, world};

#[tokio::test]
async fn an_update_with_no_running_chat_streams_its_output_then_reports_the_new_version() {
    let world = world(held_success, Duration::from_secs(30));
    let client = world.server.client();
    let started: AgentUpdateReply = {
        let reply = start(&client).await;

        assert_eq!(reply.status, 202, "{}", reply.body);

        reply.json()
    };

    assert_eq!(started.update.outcome, UpdateOutcome::Running);
    assert_eq!(started.update.from_version.as_deref(), Some("0.150.0"));

    let began = Instant::now();
    let seen_early = loop {
        let now = current_update(&client, "codex").await;

        if now.output.contains("Downloading") {
            break now;
        }

        assert!(
            began.elapsed() < Duration::from_secs(5),
            "no output streamed"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    };

    assert_eq!(
        seen_early.outcome,
        UpdateOutcome::Running,
        "output came before the end"
    );
    world.release_update();

    let done = finished_update(&client, "codex").await;

    assert_eq!(done.outcome, UpdateOutcome::Updated);
    assert_eq!(done.to_version.as_deref(), Some("0.200.0"));
    assert!(done.output.contains("Installed"));

    let agents = list(&client, false).await;

    assert_eq!(
        view(&agents, Harness::Codex).version.as_deref(),
        Some("0.200.0")
    );
}

#[tokio::test]
async fn a_second_press_while_one_update_runs_follows_it_instead_of_starting_another() {
    let world = world(held_success, Duration::from_secs(30));
    let client = world.server.client();

    assert_eq!(start(&client).await.status, 202);

    let second = start(&client).await;

    assert_eq!(second.status, 200, "{}", second.body);
    assert!(second.json::<AgentUpdateReply>().replayed);

    world.release_update();
    finished_update(&client, "codex").await;

    assert_eq!(world.fakes.count("update"), 1);
}

#[tokio::test]
async fn a_failing_updater_is_failed_with_its_exit_code_and_last_line() {
    let world = world(
        |_| "{ echo Fetching; echo 'EACCES: permission denied'; } >&2; exit 1".to_owned(),
        Duration::from_secs(30),
    );
    let client = world.server.client();

    start(&client).await;

    let done = finished_update(&client, "codex").await;

    assert_eq!(done.outcome, UpdateOutcome::Failed);
    assert_eq!(done.exit_code, Some(1));
    assert_eq!(done.last_line.as_deref(), Some("EACCES: permission denied"));
}

#[tokio::test]
async fn an_updater_past_its_limit_is_unknown_not_failed_and_leaves_nothing_running() {
    let world = world(
        |_| "echo started; sleep 71".to_owned(),
        Duration::from_millis(600),
    );
    let client = world.server.client();

    start(&client).await;

    let done = finished_update(&client, "codex").await;

    assert_eq!(done.outcome, UpdateOutcome::Unknown);
    assert!(done.last_line.unwrap().contains("Refresh"));

    let ps = std::process::Command::new("ps")
        .args(["-axo", "command"])
        .output()
        .unwrap();
    let listing = String::from_utf8_lossy(&ps.stdout);
    let left: Vec<&str> = listing
        .lines()
        .filter(|line| line.trim() == "sleep 71")
        .collect();

    assert!(
        left.is_empty(),
        "the updater child outlived the limit: {left:?}"
    );
}

#[tokio::test]
async fn an_update_secret_in_the_output_is_redacted_before_the_page_sees_it() {
    let world = world(
        |_| "echo 'using token sk-live-0123456789abcdefghij now'".to_owned(),
        Duration::from_secs(30),
    );
    let client = world.server.client();

    start(&client).await;

    let done = finished_update(&client, "codex").await;

    assert!(!done.output.contains("sk-live"), "{}", done.output);
}
