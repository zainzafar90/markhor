#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point, Script};

use support::flow::{create_conversation, send_new};
use support::schedule::{
    chat_target, create_task, every_body, move_clock, runs, wait_runs, wait_state,
};
use support::server::TestServer;

const TASK: &str = "01920000-0000-7000-8000-00000000d001";
const STEP: i64 = 15 * 60;

#[tokio::test]
async fn a_due_run_is_skipped_while_the_last_run_of_that_task_is_still_going() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();

    barriers.arm(Point::MidStream);
    adapter.push_script(
        Script::new()
            .session()
            .barrier(Point::MidStream)
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, STEP + 1);
    support::control::reached(&barriers, Point::MidStream).await;
    wait_state(&client, TASK, "running").await;
    move_clock(&barriers, STEP);

    let found = wait_runs(&client, TASK, 2).await;

    assert_eq!(found[0]["state"], "skipped");
    assert_eq!(found[0]["reason"], "still running");
    assert_eq!(adapter.starts().len(), 1);

    barriers.release(Point::MidStream);
    wait_state_of(&client, "done").await;
}

async fn wait_state_of(client: &support::client::Client, state: &str) {
    let deadline = std::time::Instant::now() + support::flow::WAIT;

    loop {
        let found = runs(client, TASK).await;

        if found.iter().any(|run| run["state"] == state) {
            return;
        }

        assert!(
            std::time::Instant::now() < deadline,
            "no run became {state}"
        );
        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn a_run_into_a_busy_chat_queues_behind_the_running_turn() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let barriers = adapter.barriers();

    barriers.arm(Point::MidStream);
    adapter.push_script(
        Script::new()
            .session()
            .barrier(Point::MidStream)
            .completed(),
    );

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let chat = create_conversation(&client).await;

    send_new(&client, chat, "typed by a person").await;
    support::control::reached(&barriers, Point::MidStream).await;
    create_task(&client, &every_body(TASK, chat_target(chat), 15)).await;
    move_clock(&barriers, STEP + 1);

    let queued = wait_state(&client, TASK, "queued").await;

    assert_eq!(adapter.starts().len(), 1, "the scheduled prompt waits");
    assert!(queued["command_id"].is_string());

    barriers.release(Point::MidStream);
    wait_state(&client, TASK, "done").await;
    assert_eq!(adapter.starts().len(), 2);
}
