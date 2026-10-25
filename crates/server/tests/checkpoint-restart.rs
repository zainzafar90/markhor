#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use uuid::Uuid;
use zenro_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use zenro_contract::command::CommandStatus;

use support::checkpoint::{Rig, read, restore, rig, turn, write};
use support::control::reached;
use support::flow::{send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;
use support::workspace::{error_code, new_chat};

#[tokio::test]
async fn kill_nine_during_a_restore_puts_every_file_back_at_boot() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let first = turn(&rig, |repo| {
        write(repo, "README.md", "turn one\n");
        write(repo, "new.txt", "made by the agent\n");
    })
    .await;
    let request = Uuid::now_v7();
    let Rig {
        server,
        barriers,
        client,
        repo,
        chat,
        ..
    } = rig;

    barriers.arm(Point::MidRestore);

    let pending = tokio::spawn({
        let client = client.clone();
        let body = serde_json::json!({ "request_id": request, "run_id": first, "paths": ["README.md", "new.txt"] });

        async move {
            let path = format!("/v1/conversations/{chat}/restore");

            client.post(&path, &body).await
        }
    });

    reached(&barriers, Point::MidRestore).await;

    assert!(!repo.join("new.txt").exists(), "the restore got half way");

    server.crash();
    pending.abort();

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter);

    assert_eq!(read(&repo, "README.md"), "turn one\n");
    assert_eq!(read(&repo, "new.txt"), "made by the agent\n");

    let state: String = database(dir.path())
        .query_row("SELECT state FROM checkpoint_restores", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(state, "recovered");
    server.stop();
}

#[tokio::test]
async fn a_run_active_in_another_chat_of_the_same_folder_refuses_the_restore() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let first = turn(&rig, |repo| write(repo, "new.txt", "x")).await;
    let (other, created) = new_chat(&rig.client, rig.project, "in_folder").await;

    assert_eq!(created.status, 201, "{}", created.body);
    rig.adapter.push_script(
        Script::new()
            .session()
            .text("busy")
            .barrier(Point::MidStream)
            .completed(),
    );
    rig.barriers.arm(Point::MidStream);

    let command = send_new(&rig.client, other, "work").await;

    reached(&rig.barriers, Point::MidStream).await;

    let reply = restore(&rig, first, Uuid::now_v7(), &["new.txt"]).await;

    assert_eq!(reply.status, 409, "{}", reply.body);
    assert_eq!(error_code(&reply), "run_active");
    assert!(rig.repo.join("new.txt").exists(), "nothing was touched");

    rig.barriers.release(Point::MidStream);
    wait_status(&rig.client, other, command, CommandStatus::Completed).await;
    tokio::time::sleep(Duration::from_millis(50)).await;

    let after = restore(&rig, first, Uuid::now_v7(), &["new.txt"]).await;

    assert_eq!(after.status, 200, "{}", after.body);
}
