#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, Point};

use support::flow::send_new;
use support::schedule::{move_clock, runs, wait_state};
use support::schedule_resume::{HOUR, limited_chat, offer, resume};

const TASK: &str = "01920000-0000-7000-8000-00000000d004";
const OTHER_DEVICE: &str = "01920000-0000-7000-8000-00000000d005";

#[tokio::test]
async fn a_manual_send_between_the_claim_and_the_delivery_stops_the_resume() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;

    barriers.arm(Point::AfterScheduleClaim);
    resume(&client, chat, TASK, &found["run_id"]).await;
    move_clock(&barriers, HOUR + 120);
    support::control::reached(&barriers, Point::AfterScheduleClaim).await;
    send_new(&client, chat, "I'll do it myself").await;
    barriers.release(Point::AfterScheduleClaim);

    let failed = wait_state(&client, TASK, "failed").await;

    assert_eq!(failed["reason"], "chat moved on");
    assert!(failed["command_id"].is_null());
    server.stop();
}

#[tokio::test]
async fn two_devices_asking_for_the_same_resume_make_one_task() {
    let dir = tempfile::tempdir().unwrap();
    let barriers = Barriers::new();
    let (server, chat) = limited_chat(dir.path(), &barriers).await;
    let client = server.client();
    let found = offer(&client, chat).await;
    let first = resume(&client, chat, TASK, &found["run_id"]).await;
    let second = resume(&client, chat, OTHER_DEVICE, &found["run_id"]).await;

    assert_eq!(first.status, 201, "{}", first.body);
    assert_eq!(second.status, 200, "{}", second.body);
    assert_eq!(second.value()["task"]["task_id"], TASK);

    move_clock(&barriers, HOUR + 120);
    wait_state(&client, TASK, "done").await;

    assert_eq!(runs(&client, TASK).await.len(), 1);
    assert_eq!(
        client.get("/v1/schedule/tasks").await.value()["tasks"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    server.stop();
}
