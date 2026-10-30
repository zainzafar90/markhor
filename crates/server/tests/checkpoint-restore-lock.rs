#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_adapter_fake::Point;
use markhor_contract::command::CommandStatus;
use support::checkpoint::{restore, rig, turn, write};
use support::control::reached;
use support::flow::{command_status, send_new, wait_status};
use support::workspace::new_chat;
use uuid::Uuid;

#[tokio::test]
async fn a_restore_holds_the_folder_against_new_runs_until_settlement() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "new.txt", "agent\n")).await;
    let (other, created) = new_chat(&rig.client, rig.project, "in_folder").await;

    assert_eq!(created.status, 201, "{}", created.body);
    rig.barriers.arm(Point::MidRestore);

    let restoring = restore(&rig, run, Uuid::now_v7(), &["new.txt"]);
    let checking = async {
        reached(&rig.barriers, Point::MidRestore).await;

        let command = send_new(&rig.client, other, "wait for restore").await;

        tokio::time::sleep(Duration::from_millis(100)).await;

        let status = command_status(&rig.client, other, command).await;

        rig.barriers.release(Point::MidRestore);
        wait_status(&rig.client, other, command, CommandStatus::Completed).await;

        assert_eq!(status, CommandStatus::Queued);
    };
    let (reply, ()) = tokio::join!(restoring, checking);

    assert_eq!(reply.status, 200, "{}", reply.body);
}
