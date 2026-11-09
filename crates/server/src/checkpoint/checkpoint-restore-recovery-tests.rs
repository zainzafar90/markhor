use std::path::Path;
use std::time::Duration;

use markhor_adapter_fake::Barriers;
use markhor_contract::ids::{ProjectId, RunId};

use crate::checkpoint::restore_log::{RestoreRow, insert_restore};
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store_lock_tests::{add_chat, fixture};

const MISSING_TREE: &str = "1111111111111111111111111111111111111111";

async fn open_restore(checkpoints: &Checkpoints, project: ProjectId, cwd: &Path) {
    let chat = add_chat(&checkpoints.inner.store, project, cwd).await;
    let row = RestoreRow {
        restore_id: "interrupted".to_owned(),
        conversation_id: chat,
        state: "started".to_owned(),
        safety_tree: MISSING_TREE.to_owned(),
        root_cwd: Some(cwd.to_str().unwrap().to_owned()),
        safety_modes: std::collections::HashMap::new(),
        after_checkpoint: 0,
        paths: vec!["file.txt".to_owned()],
        names: Default::default(),
    };

    checkpoints
        .inner
        .store
        .write(move |conn| insert_restore(conn, &row, RunId::new_v7()))
        .await
        .unwrap();
}

async fn restore_state(checkpoints: &Checkpoints) -> String {
    checkpoints
        .inner
        .store
        .read(|conn| {
            Ok(
                conn.query_row("SELECT state FROM checkpoint_restores", [], |row| {
                    row.get(0)
                })?,
            )
        })
        .await
        .unwrap()
}

#[tokio::test]
async fn boot_survives_lost_safety_objects_and_keeps_that_folder_blocked() {
    let dir = tempfile::tempdir().unwrap();
    let (checkpoints, _, project) = fixture(dir.path()).await;
    let repo = dir.path().join("repo");

    open_restore(&checkpoints, project, &repo).await;

    let recovered = checkpoints.recover(&Barriers::new()).await;

    assert!(recovered.is_ok(), "one bad row stopped boot");
    assert_eq!(restore_state(&checkpoints).await, "started");
    assert!(
        checkpoints
            .inner
            .folders
            .acquire(repo.to_str().unwrap(), Duration::from_millis(50))
            .await
            .unwrap()
            .is_none(),
        "the unrepaired folder was left open to other work"
    );
}

#[tokio::test]
async fn boot_survives_a_deleted_restore_folder_and_keeps_it_blocked() {
    let dir = tempfile::tempdir().unwrap();
    let (checkpoints, _, project) = fixture(dir.path()).await;
    let repo = dir.path().join("repo");

    open_restore(&checkpoints, project, &repo).await;
    std::fs::remove_dir_all(&repo).unwrap();

    let recovered = checkpoints.recover(&Barriers::new()).await;

    assert!(recovered.is_ok(), "one bad row stopped boot");
    assert_eq!(restore_state(&checkpoints).await, "started");
    assert!(
        checkpoints
            .inner
            .folders
            .acquire(repo.to_str().unwrap(), Duration::from_millis(50))
            .await
            .unwrap()
            .is_none(),
        "the unrepaired folder was left open to other work"
    );
}
