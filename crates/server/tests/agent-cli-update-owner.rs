#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

use support::agent_cli::finished_update;
use support::agent_update::{slow_success, start, world};
use support::recovery::database;

fn rows(dir: &Path) -> i64 {
    database(dir)
        .query_row(
            "SELECT COUNT(*) FROM shared_processes WHERE harness = 'codex update'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

fn pid_file(version_file: &Path) -> PathBuf {
    version_file.with_file_name("updater-child.pid")
}

/* the helper outlives the updater's shell if nothing ends the group */
fn lingering(version_file: &Path) -> String {
    format!(
        "sleep 120 & echo $! > '{}'; wait",
        pid_file(version_file).display()
    )
}

fn alive(pid: &str) -> bool {
    Command::new("kill")
        .args(["-0", pid])
        .output()
        .unwrap()
        .status
        .success()
}

async fn child_pid(world_dir: &Path) -> String {
    let file = world_dir.join("updater-child.pid");
    let deadline = Instant::now() + Duration::from_secs(10);

    while Instant::now() < deadline {
        if let Ok(text) = std::fs::read_to_string(&file)
            && !text.trim().is_empty()
        {
            return text.trim().to_owned();
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    panic!("the updater never started its helper");
}

#[tokio::test]
async fn a_running_update_is_recorded_and_forgotten_when_it_ends() {
    let world = world(slow_success, Duration::from_secs(30));
    let client = world.server.client();
    let dir = world.server.data_dir.clone();

    assert_eq!(start(&client).await.status, 202);
    let deadline = Instant::now() + Duration::from_secs(5);

    while rows(&dir) == 0 && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    assert_eq!(rows(&dir), 1, "a crash would lose the updater");

    finished_update(&client, "codex").await;

    assert_eq!(rows(&dir), 0);
}

#[tokio::test]
async fn a_server_stop_ends_the_updater_and_everything_it_started() {
    let world = world(lingering, Duration::from_secs(120));
    let client = world.server.client();
    let dir = world.server.data_dir.clone();

    assert_eq!(start(&client).await.status, 202);

    let pid = child_pid(&dir).await;

    assert!(alive(&pid));
    world.server.stop();

    let deadline = Instant::now() + Duration::from_secs(10);

    while alive(&pid) && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    assert!(!alive(&pid), "the updater's helper outlived the server");
    assert_eq!(rows(&dir), 0);
}
