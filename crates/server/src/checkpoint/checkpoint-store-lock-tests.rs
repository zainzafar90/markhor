use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, ProjectId, RunId};
use markhor_contract::turn_diff::TurnUntil;
use tokio::sync::Notify;

use crate::checkpoint::attempt::Job;
use crate::checkpoint::service::Checkpoints;
use crate::checkpoint::store::ProjectStore;
use crate::checkpoint::turn_patch::PatchAsk;
use crate::dispatch::folder_locks::FolderLocks;
use crate::store::handle::Store;

pub(super) async fn fixture(root: &Path) -> (Checkpoints, ProjectStore, ProjectId) {
    let repo = root.join("repo");

    std::fs::create_dir_all(&repo).unwrap();
    assert!(
        std::process::Command::new("git")
            .args(["init", "-q"])
            .current_dir(&repo)
            .status()
            .unwrap()
            .success()
    );
    std::fs::write(repo.join("file.txt"), "checkpoint bytes").unwrap();

    let database = Store::open(&root.join("markhor.sqlite3")).await.unwrap();
    let project = ProjectId::new_v7();
    let path = repo.to_str().unwrap().to_owned();

    database.write(move |conn| {
        conn.execute(
            "INSERT INTO projects (project_id, name, path, default_harness, created_at, last_active_at)
             VALUES (?1, 'test', ?2, 'fake', 'now', 'now')",
            rusqlite::params![project.to_string(), path],
        )?;

        Ok(())
    }).await.unwrap();

    let checkpoints =
        Checkpoints::open(root, database, FolderLocks::new(Arc::new(Notify::new()))).unwrap();
    let store = ProjectStore::new(&checkpoints.inner.root, project);

    store
        .prepare(&repo.join(".git/objects"), &repo.join(".git/info/exclude"))
        .unwrap();

    (checkpoints, store, project)
}

#[tokio::test]
async fn a_capture_from_a_new_chat_waits_for_store_maintenance() {
    let dir = tempfile::tempdir().unwrap();
    let (checkpoints, store, _) = fixture(dir.path()).await;
    let gate = checkpoints.store_lock(&store);
    let maintenance = gate.write().await;
    let job = Job::new(
        store,
        ConversationId::new_v7(),
        &dir.path().join("repo"),
        None,
    );
    let capture = checkpoints.attempt(job, Duration::from_secs(5));

    tokio::pin!(capture);

    assert!(
        tokio::time::timeout(Duration::from_millis(200), &mut capture)
            .await
            .is_err(),
        "capture wrote during store maintenance"
    );
    drop(maintenance);
    assert!(capture.await.is_ok());
}

#[tokio::test]
async fn pruning_waits_for_captures_before_reclaiming_their_objects() {
    let dir = tempfile::tempdir().unwrap();
    let (checkpoints, store, project) = fixture(dir.path()).await;
    let gate = checkpoints.store_lock(&store);
    let capture = gate.read().await;
    let prune = checkpoints.prune(project, &store, u64::MAX);

    tokio::pin!(prune);

    assert!(
        tokio::time::timeout(Duration::from_millis(200), &mut prune)
            .await
            .is_err(),
        "gc ran while a capture could write"
    );
    drop(capture);
    prune.await.unwrap();
}

const EMPTY_TREE: &str = "4b825dc642cb6eb9a060e54bf8d69288fbee4904";

pub(super) async fn add_chat(database: &Store, project: ProjectId, cwd: &Path) -> ConversationId {
    let chat = ConversationId::new_v7();
    let cwd = cwd.to_str().unwrap().to_owned();

    database
        .write(move |conn| {
            conn.execute(
                "INSERT INTO conversations (conversation_id, title, cwd, default_model,
                 native_session_id, last_activity_at, harness, project_id)
             VALUES (?1, 'test', ?2, 'default', 'test', 'now', 'fake', ?3)",
                rusqlite::params![chat.to_string(), cwd, project.to_string()],
            )?;

            Ok(())
        })
        .await
        .unwrap();

    chat
}

#[tokio::test]
async fn a_turn_patch_waits_for_store_maintenance_before_reading_objects() {
    let dir = tempfile::tempdir().unwrap();
    let (checkpoints, store, project) = fixture(dir.path()).await;
    let chat = add_chat(&checkpoints.inner.store, project, &dir.path().join("repo")).await;
    let run = RunId::new_v7();

    checkpoints.inner.store.write(move |conn| {
        for kind in ["start", "end"] {
            conn.execute(
                "INSERT INTO checkpoints (conversation_id, run_id, kind, status, tree_id, captured_at)
                 VALUES (?1, ?2, ?3, 'ready', ?4, 'now')",
                rusqlite::params![chat.to_string(), run.to_string(), kind, EMPTY_TREE],
            )?;
        }

        Ok(())
    }).await.unwrap();

    let gate = checkpoints.store_lock(&store);
    let maintenance = gate.write().await;
    let ask = PatchAsk {
        tree: None,
        path: "file.txt".to_owned(),
        old_path: None,
        path_hex: None,
        old_path_hex: None,
    };
    let patch = checkpoints.turn_patch(chat, run, TurnUntil::End, ask);

    tokio::pin!(patch);

    assert!(
        tokio::time::timeout(Duration::from_millis(200), &mut patch)
            .await
            .is_err(),
        "a patch read the store during maintenance"
    );
    drop(maintenance);

    let read = patch.await.unwrap_err();

    assert!(read.to_string().contains("not in this diff"), "{read}");
}
