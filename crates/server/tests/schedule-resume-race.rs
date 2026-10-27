#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use zenro_adapter_fake::{Barriers, Point};

use support::flow::send_new;
use support::schedule::{move_clock, wait_state};
use support::schedule_resume::{HOUR, limited_chat, offer, resume};

const TASK: &str = "01920000-0000-7000-8000-00000000d004";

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
