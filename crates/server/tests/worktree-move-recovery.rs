#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use rusqlite::{Connection, params};
use serde_json::json;

use support::server::TestServer;
use support::workspace::{home, make_repo, open_project, worktree_chat};

#[tokio::test]
async fn restart_completes_move_after_folder_removal_before_cwd_commit() {
    let dir = tempfile::tempdir().unwrap();
    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (chat, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap());
    let db = Connection::open(dir.path().join("markhor.sqlite3")).unwrap();

    std::fs::write(folder.join("README.md"), "survives crash\n").unwrap();
    db.execute_batch(
        "CREATE TRIGGER fail_move_commit BEFORE UPDATE OF cwd ON conversations
         BEGIN SELECT RAISE(ABORT, 'injected move commit failure'); END;",
    )
    .unwrap();

    let failed = client
        .post(
            &format!("/v1/conversations/{chat}/move-to-local"),
            &json!({}),
        )
        .await;

    assert_eq!(failed.status, 500, "{}", failed.body);
    assert_eq!(failed.value()["error"], "persistence_failed");
    assert!(!folder.exists());
    assert_eq!(
        std::fs::read_to_string(repo.join("README.md")).unwrap(),
        "survives crash\n"
    );

    db.execute_batch("DROP TRIGGER fail_move_commit;").unwrap();
    server.crash();

    let restarted = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let deadline = Instant::now() + Duration::from_secs(5);

    loop {
        let cwd: String = db
            .query_row(
                "SELECT cwd FROM conversations WHERE conversation_id = ?1",
                params![chat.to_string()],
                |row| row.get(0),
            )
            .unwrap();

        if cwd == repo.to_str().unwrap() {
            break;
        }

        assert!(
            Instant::now() < deadline,
            "chat still points at removed folder: {cwd}"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let folder_events: i64 = db.query_row(
        "SELECT COUNT(*) FROM journal WHERE conversation_id = ?1 AND type = 'conversation.folder_changed'",
        params![chat.to_string()],
        |row| row.get(0),
    ).unwrap();

    assert_eq!(folder_events, 1);
    assert_eq!(
        db.query_row(
            "SELECT state FROM worktrees WHERE worktree_id = ?1",
            params![created["worktree_id"].as_str().unwrap()],
            |row| row.get::<_, String>(0),
        )
        .unwrap(),
        "removed"
    );
    restarted.crash();

    let _again = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let folder_events: i64 = db.query_row(
        "SELECT COUNT(*) FROM journal WHERE conversation_id = ?1 AND type = 'conversation.folder_changed'",
        params![chat.to_string()],
        |row| row.get(0),
    ).unwrap();

    assert_eq!(folder_events, 1, "recovery emits one durable divider");
}
