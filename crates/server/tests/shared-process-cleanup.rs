#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::os::unix::process::CommandExt;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use zenro_adapter_fake::{Barriers, FakeAdapter};
use zenro_contract::adapter::AdapterNote;

use support::recovery::database;
use support::server::TestServer;

fn recorded(dir: &std::path::Path) -> i64 {
    database(dir)
        .query_row("SELECT COUNT(*) FROM shared_processes", [], |row| {
            row.get(0)
        })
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
    let note = AdapterNote::SharedProcess {
        process_group: server_process.id(),
    };
    let server = TestServer::start(dir.path(), adapter.clone());

    assert!(adapter.notes.send(note).await);

    let deadline = Instant::now() + Duration::from_secs(10);

    while recorded(dir.path()) == 0 {
        assert!(Instant::now() < deadline, "shared server never recorded");
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    server.stop();
    assert!(server_process.try_wait().unwrap().is_none());

    let _server = TestServer::start(dir.path(), FakeAdapter::new(Barriers::new()));

    assert!(exited(&mut server_process).await, "boot left it running");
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
        let note = AdapterNote::SharedProcess {
            process_group: child.id(),
        };

        assert!(adapter.notes.send(note).await);
    }

    let deadline = Instant::now() + Duration::from_secs(10);

    while recorded(dir.path()) < 2 {
        assert!(
            Instant::now() < deadline,
            "the replaced server lost its row"
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }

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
