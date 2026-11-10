#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::adapter::{AdapterNote, Recorded};

use support::recovery::database;
use support::server::TestServer;

fn recorded(dir: &std::path::Path) -> i64 {
    database(dir)
        .query_row(
            "SELECT COUNT(*) FROM owned_processes WHERE kind = 'shared'",
            [],
            |row| row.get(0),
        )
        .unwrap()
}

async fn exited(child: &mut Child) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);

    while Instant::now() < deadline {
        if child.try_wait().unwrap().is_some() {
            return true;
        }

        tokio::time::sleep(Duration::from_millis(50)).await;
    }

    false
}

#[tokio::test]
async fn a_shared_agent_server_left_by_a_crash_is_stopped_at_boot() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let mut server_process = Command::new("sleep")
        .arg("60")
        .process_group(0)
        .spawn()
        .unwrap();
    let (receipt, acknowledged) = Recorded::pair();
    let note = AdapterNote::SharedProcess {
        process_group: server_process.id(),
        recorded: receipt,
    };
    let server = TestServer::start(dir.path(), adapter.clone());

    assert!(adapter.notes.send(note).await);

    assert_eq!(acknowledged.await, Ok(Ok(())), "recording is acknowledged");
    assert_eq!(recorded(dir.path()), 1);

    server.stop();
    assert!(server_process.try_wait().unwrap().is_none());

    let _server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert!(exited(&mut server_process).await, "boot left it running");
    assert_eq!(recorded(dir.path()), 0);
}

#[tokio::test]
async fn a_server_that_cannot_be_recorded_is_refused_not_dropped_silently() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let mut finished = Command::new("true").process_group(0).spawn().unwrap();
    let process_group = finished.id();

    finished.wait().unwrap();

    let (receipt, acknowledged) = Recorded::pair();
    let note = AdapterNote::SharedProcess {
        process_group,
        recorded: receipt,
    };
    let _server = TestServer::start(dir.path(), adapter.clone());

    assert!(adapter.notes.send(note).await);

    assert!(matches!(acknowledged.await, Ok(Err(_))));
    assert_eq!(recorded(dir.path()), 0);
}

#[tokio::test]
async fn two_overlapping_shared_servers_are_both_owned_and_both_stopped_at_boot() {
    let dir = tempfile::tempdir().unwrap();
    let adapter = FakeAdapter::new(Barriers::new());
    let spawn = || {
        Command::new("sleep")
            .arg("60")
            .process_group(0)
            .spawn()
            .unwrap()
    };
    let (mut old, mut replacement) = (spawn(), spawn());
    let server = TestServer::start(dir.path(), adapter.clone());

    for child in [&old, &replacement] {
        let (receipt, acknowledged) = Recorded::pair();
        let note = AdapterNote::SharedProcess {
            process_group: child.id(),
            recorded: receipt,
        };

        assert!(adapter.notes.send(note).await);
        assert_eq!(acknowledged.await, Ok(Ok(())), "recording is acknowledged");
    }

    assert_eq!(recorded(dir.path()), 2, "the replaced server lost its row");
    server.stop();

    let _server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert!(
        exited(&mut old).await,
        "boot left the replaced server running"
    );
    assert!(
        exited(&mut replacement).await,
        "boot left the new server running"
    );
    assert_eq!(recorded(dir.path()), 0);
}
