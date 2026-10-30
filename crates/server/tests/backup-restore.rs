#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use markhor_contract::ids::CommandId;
use markhor_contract::reply::EnvironmentInfo;
use serde_json::Value;

use support::binary::{markhor_backup as backup, markhor_restore as restore, spawn_markhor, text};
use support::flow::{WAIT, create_conversation, journal, of_type, send_new};
use support::sse::SseStream;

const TOTAL_SENDS: usize = 40;

fn before_restore_copies(dir: &Path) -> Vec<String> {
    std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().file_name().into_string().unwrap())
        .filter(|name| name.starts_with("markhor.sqlite3.before-restore-"))
        .filter(|name| !name.ends_with("-wal") && !name.ends_with("-shm"))
        .collect()
}

#[tokio::test]
async fn a_backup_taken_mid_traffic_restores_a_consistent_prefix_and_forces_resync() {
    let dir = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let file = out.path().join("markhor.backup");
    let mut server = spawn_markhor(dir.path()).await;
    let client = server.client.clone();
    let conversation = create_conversation(&client).await;
    let accepted: Arc<Mutex<Vec<CommandId>>> = Arc::default();
    let sender = tokio::spawn({
        let (client, accepted) = (client.clone(), accepted.clone());

        async move {
            for n in 0..TOTAL_SENDS {
                let id = send_new(&client, conversation, &format!("send {n}")).await;

                accepted.lock().unwrap().push(id);
            }
        }
    });

    while accepted.lock().unwrap().len() < 5 {
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }

    let confirmed = accepted.lock().unwrap().len();
    let made = backup(dir.path(), &file).await;

    assert!(made.status.success(), "{}", text(&made.stderr));
    assert!(text(&made.stdout).contains("bytes"), "prints the size");
    assert!(text(&made.stdout).contains(file.to_str().unwrap()));
    assert_eq!(
        std::fs::metadata(&file).unwrap().permissions().mode() & 0o777,
        0o600
    );

    sender.await.unwrap();

    let old: EnvironmentInfo = client.get("/v1/environment").await.json();
    let sent = accepted.lock().unwrap().clone();

    server.child.kill().await.unwrap();

    let restored = restore(dir.path(), &file).await;

    assert!(restored.status.success(), "{}", text(&restored.stderr));
    assert_eq!(before_restore_copies(dir.path()).len(), 1, "old db kept");

    let server = spawn_markhor(dir.path()).await;
    let info: EnvironmentInfo = server.client.get("/v1/environment").await.json();

    assert_eq!(info.environment_id, old.environment_id);
    assert_eq!(info.journal_generation, old.journal_generation + 1);

    let events = journal(&server.client).await;
    let present: Vec<CommandId> = of_type(&events, "command.accepted")
        .iter()
        .map(|event| event.command_id.unwrap())
        .collect();

    assert!(present.len() >= confirmed, "every pre-backup send survives");
    assert_eq!(present, sent[..present.len()], "a consistent prefix");

    let stale = format!(
        "/v1/events?after={}&generation={}",
        old.seq, old.journal_generation
    );
    let mut stream = SseStream::open(&server.client, &stale, None).await;
    let frame = stream.next(WAIT).await.expect("resync frame");
    let body: Value = serde_json::from_str(&frame.data).unwrap();

    assert_eq!(frame.event.as_deref(), Some("resync_required"));
    assert_eq!(body["journal_generation"], info.journal_generation);
}

#[tokio::test]
async fn restore_is_refused_while_a_server_owns_the_folder() {
    let dir = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let file = out.path().join("markhor.backup");
    let server = spawn_markhor(dir.path()).await;

    create_conversation(&server.client).await;
    assert!(backup(dir.path(), &file).await.status.success());

    let refused = restore(dir.path(), &file).await;
    let stderr = text(&refused.stderr);

    assert!(!refused.status.success());
    assert!(stderr.contains("already owns the data folder"), "{stderr}");
    assert!(stderr.contains("stop that server"), "{stderr}");
    assert!(before_restore_copies(dir.path()).is_empty());
    assert_eq!(server.client.get("/v1/environment").await.status, 200);
}

#[tokio::test]
async fn restore_refuses_a_foreign_sqlite_file_and_leaves_it_byte_identical() {
    let dir = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let foreign = out.path().join("other.db");
    let conn = rusqlite::Connection::open(&foreign).unwrap();

    conn.execute_batch("PRAGMA journal_mode = WAL; CREATE TABLE notes (body TEXT);")
        .unwrap();
    conn.close().unwrap();

    let before = std::fs::read(&foreign).unwrap();
    let refused = restore(dir.path(), &foreign).await;
    let stderr = text(&refused.stderr);

    assert!(!refused.status.success());
    assert!(stderr.contains("is not a markhor backup"), "{stderr}");
    assert_eq!(std::fs::read(&foreign).unwrap(), before, "byte-identical");
    assert!(!dir.path().join("markhor.sqlite3").exists());
    assert!(!dir.path().join("markhor.sqlite3.restoring").exists());
}

#[tokio::test]
async fn backup_refuses_an_existing_target_and_an_empty_folder() {
    let dir = tempfile::tempdir().unwrap();
    let out = tempfile::tempdir().unwrap();
    let taken = out.path().join("taken.backup");
    let _server = spawn_markhor(dir.path()).await;

    std::fs::write(&taken, "keep me").unwrap();

    let refused = backup(dir.path(), &taken).await;

    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("already exists"));
    assert_eq!(std::fs::read_to_string(&taken).unwrap(), "keep me");

    let empty = tempfile::tempdir().unwrap();
    let refused = backup(empty.path(), &out.path().join("new.backup")).await;

    assert!(!refused.status.success());
    assert!(text(&refused.stderr).contains("holds no markhor database"));
    assert!(!out.path().join("new.backup").exists());
}
