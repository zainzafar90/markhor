#![allow(clippy::unwrap_used)]

use std::time::{Duration, Instant};

use markhor_contract::harness::Harness;
use markhor_contract::ids::ProjectId;

use super::*;
use crate::project::clone_slots::CloneSlots;

fn running_with(marker: &str) -> bool {
    let listed = std::process::Command::new("ps")
        .args(["-axo", "command"])
        .output()
        .unwrap();

    String::from_utf8_lossy(&listed.stdout).contains(marker)
}

async fn settles(marker: &str, wanted: bool) -> bool {
    let started = Instant::now();

    while started.elapsed() < Duration::from_secs(10) {
        if running_with(marker) == wanted {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn stopping_kills_the_whole_git_group_and_removes_the_half_made_folder() {
    let held = tempfile::tempdir().unwrap();
    let dir = std::fs::canonicalize(held.path()).unwrap();
    let store = Store::open(&dir.join("markhor.db")).await.unwrap();
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let marker = format!("127.0.0.1:{}/hang", silent.local_addr().unwrap().port());
    let url = format!("https://{marker}/site.git");
    let (path, facts) =
        new_folder_facts(&dir, ProjectId::new_v7(), "site", Harness::Claude).unwrap();
    let slots = CloneSlots::default();
    let slot = slots.admit().unwrap();
    let into = path.clone();
    let running =
        tokio::spawn(async move { slot.run(clone_once(&store, facts, &into, &url)).await });

    assert!(
        settles(&format!("remote-https origin https://{marker}"), true).await,
        "helper never started"
    );

    tokio::time::timeout(Duration::from_secs(10), slots.stop())
        .await
        .unwrap();

    assert!(running.await.unwrap().is_err());
    assert!(!path.exists(), "half-made folder left behind");
    assert!(
        settles(&marker, false).await,
        "a git helper outlived the stop"
    );
}
