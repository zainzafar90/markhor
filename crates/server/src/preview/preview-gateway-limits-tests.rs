use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::test_raw::*;
use super::test_rig::*;
use crate::preview::slot::Limits;

async fn signed_in(limits: Limits, upstream: &Upstream) -> (Rig, u16, String) {
    let rig = Rig::with(limits);
    let slot = rig.open(upstream).await;
    let cookie = rig.sign_in(&slot, None, "/").await;

    (rig, slot.gateway_port, cookie)
}

async fn closed_within(socket: &mut TcpStream, limit: Duration) -> bool {
    let mut chunk = [0; 512];

    loop {
        match tokio::time::timeout(limit, socket.read(&mut chunk)).await {
            Err(_) => return false,
            Ok(Ok(0)) | Ok(Err(_)) => return true,
            Ok(Ok(_)) => {}
        }
    }
}

#[tokio::test]
async fn only_the_zenro_ui_may_frame_a_page_and_the_dev_servers_own_rules_are_replaced() {
    let up = Upstream::start(|_| {
        ok(
            "x-frame-options: DENY\r\ncontent-security-policy: default-src 'self'; frame-ancestors 'none'\r\n",
            "x",
        )
    })
    .await;
    let (_rig, port, cookie) = signed_in(Limits::default(), &up).await;
    let reply = raw(port, &get("/", Some(&cookie))).await;
    let policies = reply.headers("content-security-policy");

    assert!(reply.header("x-frame-options").is_none());
    assert_eq!(
        policies,
        [
            "default-src 'self'",
            "frame-ancestors http://100.64.0.9:7420"
        ]
    );
}

#[tokio::test]
async fn a_body_declared_over_the_limit_is_refused_before_the_dev_server_hears_of_it() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let limits = Limits {
        body: 1024,
        ..Limits::default()
    };
    let (_rig, port, cookie) = signed_in(limits, &up).await;
    let request = format!(
        "POST /up HTTP/1.1\r\nhost: h:1\r\ncookie: {cookie}\r\ncontent-length: 2048\r\n\
         connection: close\r\n\r\n"
    );
    let reply = raw(port, &request).await;

    assert_eq!(reply.status, 413);
    assert!(up.heads().is_empty());
}

#[tokio::test]
async fn a_websocket_upgrade_is_tunnelled_both_ways_with_a_local_origin_for_the_dev_server() {
    let up = Upstream::start(
        |head| match head.to_lowercase().contains("upgrade: websocket") {
            true => Reply::EchoUpgrade,
            false => ok("", "no"),
        },
    )
    .await;
    let (_rig, port, cookie) = signed_in(Limits::default(), &up).await;
    let mut socket = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let handshake = format!(
        "GET /?token=x HTTP/1.1\r\nhost: 100.64.0.9:9\r\ncookie: {cookie}\r\nconnection: Upgrade\r\n\
         upgrade: websocket\r\norigin: http://100.64.0.9:9\r\nsec-websocket-key: k\r\n\
         sec-websocket-protocol: vite-hmr\r\n\r\n"
    );

    socket.write_all(handshake.as_bytes()).await.unwrap();

    let mut head = Vec::new();
    let mut byte = [0; 1];

    while !head.ends_with(b"\r\n\r\n") {
        socket.read_exact(&mut byte).await.unwrap();
        head.push(byte[0]);
    }

    assert!(String::from_utf8_lossy(&head).starts_with("HTTP/1.1 101"));

    socket.write_all(b"hmr-update").await.unwrap();

    let mut echoed = [0; 10];

    socket.read_exact(&mut echoed).await.unwrap();

    let seen = up.heads().remove(0).to_lowercase();

    assert_eq!(&echoed, b"hmr-update");
    assert!(seen.contains(&format!("origin: http://localhost:{}", up.addr.port())));
    assert!(seen.contains("sec-websocket-protocol: vite-hmr"));
    assert!(!seen.contains("__zenro"));
}

#[tokio::test]
async fn a_page_on_another_slot_cannot_open_a_websocket_with_this_slots_cookie() {
    let up = Upstream::start(|_| Reply::EchoUpgrade).await;
    let (_rig, port, cookie) = signed_in(Limits::default(), &up).await;
    let handshake = format!(
        "GET / HTTP/1.1\r\nhost: 100.64.0.9:9\r\ncookie: {cookie}\r\nconnection: Upgrade, close\r\n\
         upgrade: websocket\r\norigin: http://100.64.0.9:10\r\nsec-websocket-key: k\r\n\r\n"
    );
    let reply = raw(port, &handshake).await;

    assert_eq!(reply.status, 403);
    assert!(up.heads().is_empty());
}

#[tokio::test]
async fn connections_past_the_slots_limit_are_dropped_until_one_frees() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let limits = Limits {
        connections: 2,
        ..Limits::default()
    };
    let (_rig, port, cookie) = signed_in(limits, &up).await;
    let first = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let second = TcpStream::connect(("127.0.0.1", port)).await.unwrap();

    tokio::time::sleep(Duration::from_millis(100)).await;

    let mut third = TcpStream::connect(("127.0.0.1", port)).await.unwrap();

    assert!(closed_within(&mut third, Duration::from_secs(2)).await);

    drop(first);
    tokio::time::sleep(Duration::from_millis(200)).await;

    let reply = raw(port, &get("/", Some(&cookie))).await;

    assert_eq!(reply.status, 200);
    drop(second);
}

#[tokio::test]
async fn an_open_websocket_tunnel_keeps_its_connection_slot() {
    let up = Upstream::start(
        |head| match head.to_lowercase().contains("upgrade: websocket") {
            true => Reply::EchoUpgrade,
            false => ok("", "x"),
        },
    )
    .await;
    let limits = Limits {
        connections: 1,
        ..Limits::default()
    };
    let (_rig, port, cookie) = signed_in(limits, &up).await;
    let mut tunnel = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let handshake = format!(
        "GET / HTTP/1.1\r\nhost: 100.64.0.9:9\r\ncookie: {cookie}\r\nconnection: Upgrade\r\n\
         upgrade: websocket\r\norigin: http://100.64.0.9:9\r\nsec-websocket-key: k\r\n\r\n"
    );

    tunnel.write_all(handshake.as_bytes()).await.unwrap();
    tunnel.write_all(b"ping").await.unwrap();

    let mut seen = [0; 4];
    let mut head = Vec::new();

    while !head.ends_with(b"\r\n\r\n") {
        let mut byte = [0; 1];

        tunnel.read_exact(&mut byte).await.unwrap();
        head.push(byte[0]);
    }

    tunnel.read_exact(&mut seen).await.unwrap();
    assert_eq!(&seen, b"ping");

    let mut second = TcpStream::connect(("127.0.0.1", port)).await.unwrap();

    assert!(
        closed_within(&mut second, Duration::from_secs(2)).await,
        "a tunnel outlived its slot in the limit"
    );

    drop(tunnel);
    tokio::time::sleep(Duration::from_millis(300)).await;

    let reply = raw(port, &get("/", Some(&cookie))).await;

    assert_eq!(reply.status, 200);
}
