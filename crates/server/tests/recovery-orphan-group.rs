#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::process::CommandExt;
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::command::CommandStatus;
use rusqlite::params;

use support::flow::{WAIT, command_status, create_conversation, send_new, wait_status};
use support::recovery::{active_run_id, database, hanging_prompt, recorded_group, wait_reconciled};
use support::server::TestServer;

fn group_alive(group: u32) -> bool {
    /* SAFETY: signal 0 only checks existence */
    unsafe { libc::killpg(group as libc::pid_t, 0) == 0 }
}

#[tokio::test]
async fn a_group_with_a_live_child_keeps_its_owner_record_after_the_run_is_marked() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();
    let conversation = create_conversation(&client).await;
    let command = send_new(&client, conversation, &hanging_prompt("unknown", false)).await;

    wait_status(&client, conversation, command, CommandStatus::Running).await;
    server.crash();

    /* the leader is gone and reaped; its child still runs in the group */
    let mut leader = std::process::Command::new("sh")
        .args(["-c", "sleep 300 & exit 0"])
        .process_group(0)
        .spawn()
        .unwrap();
    let group = leader.id();

    leader.wait().unwrap();
    database(dir.path())
        .execute(
            "INSERT INTO run_processes VALUES (?1, ?2, 'Thu Jan  1 00:00:00 1970')",
            params![active_run_id(dir.path()), group],
        )
        .unwrap();

    let server = TestServer::start(dir.path(), adapter.clone());
    let client = server.client();

    wait_reconciled(&client).await;
    assert_eq!(
        command_status(&client, conversation, command).await,
        CommandStatus::DispatchUnknown
    );
    assert!(
        group_alive(group),
        "the child is not ours to kill unverified"
    );
    assert_eq!(
        recorded_group(dir.path()),
        Some(group),
        "ownership dropped while a child lives"
    );

    /* once the child is gone, the next boot forgets the record */
    /* SAFETY: the group this test made */
    unsafe { libc::killpg(group as libc::pid_t, libc::SIGKILL) };
    server.crash();

    let _server = TestServer::start(dir.path(), adapter);
    let deadline = Instant::now() + WAIT;

    while recorded_group(dir.path()).is_some() {
        assert!(Instant::now() < deadline, "the record was never forgotten");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}
