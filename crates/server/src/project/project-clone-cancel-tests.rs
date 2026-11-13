#![allow(clippy::unwrap_used)]

use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::harness::Harness;
use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;

use super::*;
use crate::adapter_select::Adapters;
use crate::project::clone_claim::cancel_clone;
use crate::project::clone_slots::CloneSlots;
use crate::project::paths::WorkspaceRoots;
use crate::project::row::find_project;

async fn helper_runs(marker: &str) -> bool {
    let started = Instant::now();

    while started.elapsed() < Duration::from_secs(10) {
        let listed = std::process::Command::new("ps")
            .args(["-axo", "command"])
            .output()
            .unwrap();

        if String::from_utf8_lossy(&listed.stdout).contains(marker) {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn cancel_stops_a_running_clone_and_keeps_no_folder_or_row() {
    let held = tempfile::tempdir().unwrap();
    let home = std::fs::canonicalize(held.path()).unwrap();
    let store = Store::open(&home.join("markhor.db")).await.unwrap();
    let roots = WorkspaceRoots::resolve(&home, None).unwrap();
    let adapters = Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap();
    let clones = CloneSlots::default();
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let marker = format!("127.0.0.1:{}/cancel", silent.local_addr().unwrap().port());
    let id = ProjectId::new_v7();
    let body = CloneProject {
        project_id: id,
        url: format!("https://{marker}/site.git"),
        name: None,
        default_harness: Some(Harness::Fake),
        parent_path: None,
    };
    let ctx = ProjectContext {
        store: &store,
        roots: &roots,
        adapters: &adapters,
        clones: &clones,
    };
    let cancel = async {
        assert!(helper_runs(&marker).await, "helper never started");
        cancel_clone(id).await;
    };
    let (cloned, ()) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(clone_project(&ctx, body), cancel)
    })
    .await
    .unwrap();

    assert!(
        matches!(cloned, Err(ref error) if error.code() == ErrorCode::CloneCancelled),
        "{cloned:?}"
    );
    assert!(
        !home.join("projects/site").exists(),
        "half-made folder kept"
    );

    let row = store
        .read(move |conn| find_project(conn, id))
        .await
        .unwrap();

    assert!(row.is_none(), "a cancelled clone wrote a row");
}

#[tokio::test]
async fn cancel_with_nothing_running_returns_at_once() {
    tokio::time::timeout(Duration::from_secs(1), cancel_clone(ProjectId::new_v7()))
        .await
        .unwrap();
}

#[tokio::test]
async fn cancel_also_ends_a_retry_waiting_on_the_same_claim() {
    let held = tempfile::tempdir().unwrap();
    let home = std::fs::canonicalize(held.path()).unwrap();
    let store = Store::open(&home.join("markhor.db")).await.unwrap();
    let roots = WorkspaceRoots::resolve(&home, None).unwrap();
    let adapters = Adapters::new(vec![(Harness::Fake, FakeAdapter::new(Barriers::new()))]).unwrap();
    let clones = CloneSlots::default();
    let silent = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let marker = format!("127.0.0.1:{}/retry", silent.local_addr().unwrap().port());
    let id = ProjectId::new_v7();
    let body = || CloneProject {
        project_id: id,
        url: format!("https://{marker}/site.git"),
        name: None,
        default_harness: Some(Harness::Fake),
        parent_path: None,
    };
    let ctx = ProjectContext {
        store: &store,
        roots: &roots,
        adapters: &adapters,
        clones: &clones,
    };
    let cancel = async {
        assert!(helper_runs(&marker).await, "helper never started");
        cancel_clone(id).await;
    };
    let (first, retry, ()) = tokio::time::timeout(Duration::from_secs(20), async {
        tokio::join!(
            clone_project(&ctx, body()),
            clone_project(&ctx, body()),
            cancel
        )
    })
    .await
    .expect("the waiting retry cloned again");

    for cloned in [first, retry] {
        assert!(
            matches!(cloned, Err(ref error) if error.code() == ErrorCode::CloneCancelled),
            "{cloned:?}"
        );
    }

    assert!(!home.join("projects/site").exists(), "folder kept");
}
