#![allow(clippy::unwrap_used, clippy::expect_used)]

mod support;

use std::time::Duration;

use markhor_contract::ids::TransferId;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use support::flow::create_conversation;
use support::hub::mint;
use support::server::TestServer;
use support::transfer_world::move_world;

/* declares a body of `declared` bytes and sends none of it */
async fn stalled_request(
    server: &TestServer,
    token: &str,
    method: &str,
    path: &str,
    declared: usize,
) -> (u16, String) {
    let head = format!(
        "{method} {path} HTTP/1.1\r\nHost: {}\r\nAuthorization: Bearer {token}\r\n\
         Content-Type: application/json\r\nConnection: close\r\n\
         Content-Length: {declared}\r\n\r\n",
        server.addr
    );
    let mut stream = TcpStream::connect(server.addr).await.unwrap();
    let mut reply = String::new();

    stream.write_all(head.as_bytes()).await.unwrap();

    let read = stream.read_to_string(&mut reply);

    tokio::time::timeout(Duration::from_secs(3), read)
        .await
        .expect("the server waited for a body it should not read")
        .unwrap();

    let status = reply.split(' ').nth(1).unwrap().parse().unwrap();

    (status, reply)
}

#[tokio::test]
async fn a_get_step_route_answers_without_waiting_for_a_body_it_never_reads() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let token = mint(mac, "vps-hub", &["--hub"]);
    let read = format!(
        "/v1/transfers/{}/source-file/patch?offset=0&len=1",
        TransferId::new_v7()
    );
    let (status, reply) = stalled_request(mac, &token, "GET", &read, 1_000_000).await;

    assert_ne!(status, 408, "{reply}");
    assert_ne!(status, 403, "{reply}");
}

#[tokio::test]
async fn a_body_over_its_routes_own_limit_is_refused_before_any_of_it_is_read() {
    let world = move_world().await;
    let mac = &world.hub.mac;
    let chat = create_conversation(&mac.client()).await;
    let token = mint(mac, "vps-hub", &["--hub"]);
    let lock = format!("/v1/transfers/{}/source/{chat}/lock", TransferId::new_v7());
    let put = format!(
        "/v1/transfers/{}/target-file/patch?offset=0",
        TransferId::new_v7()
    );
    let (small, small_reply) = stalled_request(mac, &token, "POST", &lock, 3 << 20).await;
    let (chunk, chunk_reply) = stalled_request(mac, &token, "PUT", &put, 3 << 20).await;

    assert_eq!(small, 413, "{small_reply}");
    assert_eq!(chunk, 413, "{chunk_reply}");
}
