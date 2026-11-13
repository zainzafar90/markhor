#![allow(clippy::unwrap_used)]

use std::time::{Duration, Instant};

use markhor_contract::harness::Harness;
use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;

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
    let mut slot = slots.admit().unwrap();
    let key = CloneKey {
        url: url.clone(),
        path: path.clone(),
    };
    let mut turn = claim_clone(facts.project_id, key).await.unwrap();
    let into = path.clone();
    let running =
        tokio::spawn(
            async move { clone_once(&store, facts, &into, &url, &mut slot, &mut turn).await },
        );

    assert!(
        settles(&format!("remote-https origin https://{marker}"), true).await,
        "helper never started"
    );

    tokio::time::timeout(Duration::from_secs(10), slots.stop())
        .await
        .unwrap();

    assert!(!path.exists(), "the slot freed before the folder went");
    assert!(running.await.unwrap().is_err());
    assert!(
        settles(&marker, false).await,
        "a git helper outlived the stop"
    );
}

#[tokio::test]
async fn a_finished_clone_binds_its_id_to_the_url_without_any_claim() {
    let held = tempfile::tempdir().unwrap();
    let dir = std::fs::canonicalize(held.path()).unwrap();
    let store = Store::open(&dir.join("markhor.db")).await.unwrap();
    let (_, facts) = new_folder_facts(&dir, ProjectId::new_v7(), "site", Harness::Claude).unwrap();
    let url = |name: &str| Some(format!("https://example.com/{name}/site.git"));

    record_new(&store, facts.clone(), url("a")).await.unwrap();

    let same = earlier_reply(&store, facts.clone(), url("a"))
        .await
        .unwrap();

    assert!(same.is_some_and(|reply| reply.replayed));

    for other in [url("b"), None] {
        let refused = earlier_reply(&store, facts.clone(), other).await;

        assert!(
            matches!(refused, Err(ref error) if error.code() == ErrorCode::ProjectIdConflict),
            "{refused:?}"
        );
    }
}

#[tokio::test]
async fn a_rebuilt_database_still_replays_a_same_url_clone_retry() {
    let held = tempfile::tempdir().unwrap();
    let dir = std::fs::canonicalize(held.path()).unwrap();
    let db = dir.join(crate::store::open::DATABASE_FILE);
    let store = Store::open(&db).await.unwrap();
    let (_, facts) = new_folder_facts(&dir, ProjectId::new_v7(), "site", Harness::Claude).unwrap();
    let url = Some("https://example.com/a/site.git".to_owned());

    record_new(&store, facts.clone(), url.clone())
        .await
        .unwrap();
    drop(store);
    crate::rebuild::projections::rebuild_projections(&dir).unwrap();

    let store = Store::open(&db).await.unwrap();
    let replayed = earlier_reply(&store, facts, url).await;

    assert!(
        matches!(replayed, Ok(Some(ref reply)) if reply.replayed),
        "{replayed:?}"
    );
}
