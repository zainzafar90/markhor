#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};
use markhor_contract::command::CommandStatus;

use support::checkpoint::{latest_start, rig, write};
use support::control::reached;
use support::flow::{send_new, wait_status};
use support::recovery::database;
use support::server::TestServer;

const UNREADABLE_TREE: &str = "1111111111111111111111111111111111111111";

#[tokio::test]
async fn a_stand_in_end_whose_summary_fails_is_an_error_not_a_clean_empty_turn() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;

    rig.adapter.push_script(
        Script::new()
            .session()
            .text("half")
            .barrier(Point::MidStream)
            .completed(),
    );
    rig.barriers.arm(Point::MidStream);
    send_new(&rig.client, rig.chat, "first").await;
    reached(&rig.barriers, Point::MidStream).await;

    let killed = latest_start(&rig.server.data_dir);
    let chat = rig.chat;

    write(&rig.repo, "left-behind.txt", "written before the kill\n");
    rig.server.crash();
    database(dir.path())
        .execute(
            "UPDATE checkpoints SET tree_id = ?1 WHERE run_id = ?2 AND kind = 'start'",
            [UNREADABLE_TREE, &killed.to_string()],
        )
        .unwrap();

    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    adapter.push_script(Script::new().session().text("ok").completed());
    client
        .post(
            &format!("/v1/conversations/{chat}/queue/resume"),
            &serde_json::json!({}),
        )
        .await;

    let next = send_new(&client, chat, "second").await;

    wait_status(&client, chat, next, CommandStatus::Completed).await;

    let (status, standin): (String, i64) = database(dir.path())
        .query_row(
            "SELECT status, standin FROM checkpoints WHERE run_id = ?1 AND kind = 'end'",
            [killed.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .unwrap();

    assert_eq!((status.as_str(), standin), ("error", 1));
    server.stop();
}
