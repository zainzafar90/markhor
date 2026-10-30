#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::adapter::Adapter;
use markhor_contract::harness::Harness;
use markhor_server::{Adapters, ServerConfig, WorkspaceRoots, start_server};
use support::checkpoint::{restore, rig, turn, write};
use support::control::reached;
use support::recovery::database;
use uuid::Uuid;

#[tokio::test]
async fn startup_keeps_http_closed_until_interrupted_restore_repair_finishes() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "agent\n")).await;
    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    rig.server.stop();
    database(dir.path())
        .execute("UPDATE checkpoint_restores SET state = 'started'", [])
        .unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();

    drop(listener);

    let barriers = Barriers::new();

    barriers.arm(Point::MidRestore);

    let config = config(dir.path(), addr, barriers.clone());
    let starting = start_server(config);
    let checking = async {
        reached(&barriers, Point::MidRestore).await;

        let connection = tokio::net::TcpStream::connect(addr).await;

        barriers.release(Point::MidRestore);

        assert!(
            connection.is_err(),
            "http became reachable before repair finished"
        );
    };
    let (started, ()) = tokio::join!(starting, checking);
    let server = started.unwrap();

    assert_eq!(
        std::fs::read_to_string(rig.repo.join("README.md")).unwrap(),
        "agent\n"
    );
    server.shutdown().await;
}

#[tokio::test]
async fn startup_still_serves_when_an_interrupted_restore_folder_was_deleted() {
    let dir = tempfile::tempdir().unwrap();
    let rig = rig(dir.path()).await;
    let run = turn(&rig, |repo| write(repo, "README.md", "agent\n")).await;
    let reply = restore(&rig, run, Uuid::now_v7(), &["README.md"]).await;

    assert_eq!(reply.status, 200, "{}", reply.body);
    rig.server.stop();
    database(dir.path())
        .execute("UPDATE checkpoint_restores SET state = 'started'", [])
        .unwrap();
    std::fs::remove_dir_all(&rig.repo).unwrap();

    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();

    drop(listener);

    let server = start_server(config(dir.path(), addr, Barriers::new()))
        .await
        .expect("one unrepairable restore stopped the server starting");
    let state: String = database(dir.path())
        .query_row("SELECT state FROM checkpoint_restores", [], |row| {
            row.get(0)
        })
        .unwrap();

    assert_eq!(state, "started");
    server.shutdown().await;
}

fn config(dir: &std::path::Path, bind: SocketAddr, barriers: Arc<Barriers>) -> ServerConfig {
    let adapter: Arc<dyn Adapter> = FakeAdapter::new(barriers.clone());

    ServerConfig {
        bind,
        data_dir: dir.to_path_buf(),
        web_dir: None,
        dev_origins: Vec::new(),
        adapters: Adapters::new(vec![(Harness::Fake, adapter)]).unwrap(),
        barriers,
        reconcile_timeout: markhor_server::RECONCILE_TIMEOUT,
        roots: WorkspaceRoots::resolve(&dir.join("home"), None).unwrap(),
        terminal: markhor_server::TerminalConfig::from_process(false),
        agent_cli: markhor_server::AgentCliConfig::from_process(),
    }
}
