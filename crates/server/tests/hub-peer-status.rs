#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use markhor_adapter_fake::{Barriers, FakeAdapter};
use markhor_contract::peer::{PeerList, PeerStatus};
use markhor_contract::reply::{EnvironmentInfo, ErrorCode, ErrorReply};

use support::hub::{Hub, add_peer, dir, markhor};

fn dead_address() -> String {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();

    drop(listener);
    format!("http://{addr}")
}

#[tokio::test]
async fn offline_peer_is_a_clear_503_and_listed_offline() {
    let root = tempfile::tempdir().unwrap();
    let hub = Hub::start(root.path(), FakeAdapter::new(Barriers::new()));

    add_peer(
        root.path(),
        &hub.hub,
        "studio",
        &dead_address(),
        &format!("markhor_{}_{}", "a".repeat(12), "b".repeat(64)),
    );

    let reply = hub.through("studio").get("/v1/conversations").await;
    let error: ErrorReply = reply.json();
    let list: PeerList = hub.hub.client().get("/v1/peers").await.json();
    let studio = list
        .peers
        .iter()
        .find(|peer| peer.peer_id == "studio")
        .unwrap();

    assert_eq!(reply.status, 503);
    assert_eq!(error.error, ErrorCode::PeerUnreachable);
    assert_eq!(studio.status, PeerStatus::Offline);
    assert_eq!(studio.peer_environment_id, None);
}

#[tokio::test]
async fn peer_list_shows_live_peers_with_their_environment_and_never_tokens() {
    let root = tempfile::tempdir().unwrap();
    let hub = Hub::start(root.path(), FakeAdapter::new(Barriers::new()));
    let reply = hub.hub.client().get("/v1/peers").await;
    let list: PeerList = reply.json();
    let mac: EnvironmentInfo = hub.mac.client().get("/v1/environment").await.json();
    let token = std::fs::read_to_string(root.path().join("mac.token")).unwrap();

    assert_eq!(list.peers.len(), 1);
    assert_eq!(list.peers[0].status, PeerStatus::Online);
    assert_eq!(list.peers[0].peer_environment_id, Some(mac.environment_id));
    assert!(
        !reply.body.contains(&token),
        "the peer token stays on the hub"
    );
    assert_eq!(hub.hub.anonymous().get("/v1/peers").await.status, 401);
}

#[tokio::test]
async fn revoked_hub_token_is_a_peer_rejection_not_a_browser_logout() {
    let root = tempfile::tempdir().unwrap();
    let hub = Hub::start(root.path(), FakeAdapter::new(Barriers::new()));
    let listed = markhor(&["device", "list", "--data-dir", dir(&hub.mac.data_dir)]).unwrap();
    let device_id = listed.split('\t').next().unwrap();

    markhor(&[
        "device",
        "revoke",
        device_id,
        "--data-dir",
        dir(&hub.mac.data_dir),
    ])
    .unwrap();

    let reply = hub.through("mac").get("/v1/conversations").await;
    let list: PeerList = hub.hub.client().get("/v1/peers").await.json();

    assert_eq!(reply.status, 502);
    assert_eq!(reply.json::<ErrorReply>().error, ErrorCode::PeerRejected);
    assert_eq!(list.peers[0].status, PeerStatus::Rejected);
    assert_eq!(hub.hub.client().get("/v1/conversations").await.status, 200);
}
