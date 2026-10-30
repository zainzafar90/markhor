#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_contract::adapter::Adapter;
use uuid::Uuid;

use support::checkpoint::{restore, rig, turn, write};
use support::recovery::database;

#[tokio::test]
async fn a_parked_warm_agent_never_makes_a_restore_look_like_a_live_run() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "new.txt", "agent\n")).await;

    assert_eq!(rig.adapter.warm_chats(), vec![rig.chat]);

    /* real harnesses record the parked process; the fake does not */
    database(dir.path())
        .execute(
            "INSERT INTO warm_processes (conversation_id, process_group, start_marker) VALUES (?1, 42, 'parked')",
            [rig.chat.to_string()],
        )
        .unwrap();

    let reply = restore(&rig, run, Uuid::now_v7(), &["new.txt"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    assert!(!rig.repo.join("new.txt").exists());
}
