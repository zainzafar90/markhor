#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::path::Path;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::ids::ConversationId;
use serde_json::json;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use support::control::reached;
use support::flow::{WAIT, journal, of_type};
use support::recovery::database;
use support::server::TestServer;
use support::workspace::{git, home, make_repo, only, open_project, worktree_chat, worktrees};

fn stored_state(dir: &Path, worktree_id: &str) -> String {
    database(dir)
        .query_row(
            "SELECT state FROM worktrees WHERE worktree_id = ?1",
            [worktree_id],
            |row| row.get(0),
        )
        .unwrap()
}

#[tokio::test]
async fn crash_between_worktree_add_and_record_leaves_only_an_untracked_folder() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let chat = ConversationId::new_v7();
    let body = json!({ "conversation_id": chat, "project_id": project, "mode": "worktree" });

    barriers.arm(Point::AfterWorktreeAdd);

    let pending = {
        let client = client.clone();
        let body = body.clone();

        tokio::spawn(async move {
            let mut socket = TcpStream::connect(client.addr).await.unwrap();
            let raw = client.raw_request("POST", "/v1/conversations", &[], Some(&body.to_string()));

            socket.write_all(raw.as_bytes()).await.unwrap();

            let mut bytes = Vec::new();

            socket.read_to_end(&mut bytes).await.unwrap();

            bytes
        })
    };

    reached(&barriers, Point::AfterWorktreeAdd).await;
    server.crash();
    assert!(
        tokio::time::timeout(WAIT, pending)
            .await
            .unwrap()
            .unwrap()
            .is_empty(),
        "crash sends no HTTP reply"
    );

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let client = server.client();
    let folder = repo.join(".markhor-worktrees").join(chat.to_string());
    let young = worktrees(&client, project).await;

    assert_eq!(young["untracked"], json!([]), "unfinished creation grace");
    assert!(folder.join(".git").is_file());
    std::fs::File::open(&folder)
        .unwrap()
        .set_modified(std::time::SystemTime::UNIX_EPOCH)
        .unwrap();

    let list = worktrees(&client, project).await;

    assert_eq!(
        list["worktrees"],
        json!([]),
        "no record without the transaction"
    );
    assert_eq!(list["untracked"][0]["path"], folder.to_str().unwrap());
    assert!(
        list["untracked"][0]["branch"]
            .as_str()
            .unwrap()
            .starts_with("markhor/")
    );

    let chats = client.get("/v1/conversations").await.value();

    assert_eq!(chats["conversations"], json!([]));

    let retried = client.post("/v1/conversations", &body).await;

    assert_eq!(retried.status, 201, "{}", retried.body);
    assert_eq!(retried.value()["cwd"], folder.to_str().unwrap());

    let list = worktrees(&client, project).await;

    assert_eq!(only(&list)["conversation_id"], json!(chat));
    assert_eq!(list["untracked"], json!([]));
}

#[tokio::test]
async fn crash_mid_cleanup_loses_no_work_and_settles_after_reboot() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let server = TestServer::start(dir.path(), FakeAdapter::new(barriers.clone()));
    let client = server.client();
    let repo = make_repo(&home(&server).join("site"));
    let project = open_project(&client, &repo).await;
    let (_, created) = worktree_chat(&client, project).await;
    let folder = Path::new(created["cwd"].as_str().unwrap()).to_path_buf();
    let worktree_id = created["worktree_id"].as_str().unwrap().to_owned();

    std::fs::write(folder.join("feature.txt"), "done\n").unwrap();
    git(&folder, &["add", "-A"]);
    git(&folder, &["commit", "-q", "-m", "feature"]);
    git(
        &repo,
        &[
            "merge",
            "-q",
            "--ff-only",
            &git(&folder, &["branch", "--show-current"]),
        ],
    );
    barriers.arm(Point::AfterWorktreeRemove);

    let pending = {
        let client = client.clone();
        let path = format!("/v1/worktrees/{worktree_id}/remove");

        tokio::spawn(async move { client.post(&path, &json!({})).await })
    };

    reached(&barriers, Point::AfterWorktreeRemove).await;
    assert!(!folder.exists(), "git removed the folder");
    assert_eq!(
        stored_state(dir.path(), &worktree_id),
        "active",
        "not recorded yet"
    );
    server.crash();
    let _ = pending.await;

    let server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));
    let deadline = Instant::now() + WAIT;

    while stored_state(dir.path(), &worktree_id) != "removed" {
        assert!(
            Instant::now() < deadline,
            "boot reconcile never settled the record"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    let client = server.client();

    assert_eq!(
        git(&repo, &["show", "main:feature.txt"]),
        "done",
        "work kept on main"
    );
    assert!(!git(&repo, &["worktree", "list"]).contains(folder.to_str().unwrap()));
    assert_eq!(worktrees(&client, project).await["worktrees"], json!([]));
    assert_eq!(
        of_type(&journal(&client).await, "worktree.state_changed").len(),
        1
    );
}
