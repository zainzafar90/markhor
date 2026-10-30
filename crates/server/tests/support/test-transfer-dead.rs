use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use markhor_adapter_fake::{Barriers, FakeAdapter, Point};
use markhor_contract::ids::{ConversationId, TransferId};

use crate::support::client::Client;
use crate::support::flow::journal;
use crate::support::hub::{hub_client, pair_peer};
use crate::support::server::TestServer;
use crate::support::transfer_moves::{local, peer, start_move, wait_move};
use crate::support::transfer_world::{dirty, move_world, pushed_chat};
use crate::support::workspace::git;

/* the mac holds the begin reply back, so the move is mid-copy when it dies */
async fn staged_on(mac: &Client, transfer: TransferId) {
    let started = Instant::now();

    while started.elapsed() < Duration::from_secs(30) {
        let status = mac
            .get(&format!("/v1/transfers/{transfer}/target/status"))
            .await
            .value();

        if status["state"] == "staged" {
            return;
        }

        tokio::time::sleep(Duration::from_millis(25)).await;
    }

    panic!("the mac never staged the move");
}

pub struct Dead {
    pub transfer: TransferId,
    pub target: ConversationId,
    pub chat: ConversationId,
    pub folder: PathBuf,
    pub mac_repo: PathBuf,
    pub root: PathBuf,
    pub _keep: tempfile::TempDir,
    pub hub: TestServer,
    pub before: Vec<markhor_contract::event::EventEnvelope>,
    pub status: String,
}

/* start a move, kill the mac while it holds a staged copy, and wait for unknown */
pub async fn killed_mid_copy() -> Dead {
    let world = move_world().await;
    let (chat, folder) = pushed_chat(&world, 2).await;

    dirty(&folder);

    let hub = world.hub.hub;
    let mac = world.hub.mac;
    let client = hub.client();
    let before = journal(&client).await;
    let status = git(&folder, &["status", "--porcelain"]);

    world.mac_adapter.barriers().arm(Point::AfterTransferBegin);

    let (transfer, started) = start_move(&client, chat, local(), peer("mac")).await;

    staged_on(&hub_client(&mac, "steps"), transfer).await;
    mac.crash();

    let unknown = wait_move(&client, transfer, &["unknown", "failed", "committed"]).await;

    assert_eq!(unknown["state"], "unknown", "{unknown}");

    Dead {
        transfer,
        target: serde_json::from_value(started["target_conversation_id"].clone()).unwrap(),
        chat,
        folder,
        mac_repo: world.mac_repo,
        root: world.root.path().to_path_buf(),
        _keep: world.root,
        hub,
        before,
        status,
    }
}

pub fn restart_mac(dead: &Dead) -> TestServer {
    let mac = TestServer::start(&dead.root.join("mac"), FakeAdapter::new(Barriers::new()));

    pair_peer(&dead.root, &dead.hub, "mac", &mac);

    mac
}

pub fn branches(repo: &Path) -> String {
    git(repo, &["branch", "--list"])
}
