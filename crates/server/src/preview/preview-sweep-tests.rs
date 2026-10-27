use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use zenro_contract::preview::SlotState;

use super::test_raw::*;
use super::test_rig::*;
use crate::access::device_store::{mint_device, revoke_device};
use crate::preview::slot::Limits;

#[tokio::test]
async fn a_slot_with_no_request_for_the_idle_time_closes() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let limits = Limits {
        idle: Duration::from_millis(150),
        ..Limits::default()
    };
    let rig = Rig::with(limits);
    let slot = rig.open(&up).await;

    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(!rig.previews.sweep().await);
    assert!(rig.previews.list(rig.chat).await.is_empty());
    assert!(refused(slot.gateway_port).await);
}

#[tokio::test]
async fn a_revoked_device_loses_its_preview_cookie_at_the_next_sweep_but_the_host_keeps_its() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let phone = mint_device(rig.dir.path(), "phone").unwrap();
    let slot = rig.open(&up).await;
    let phone_cookie = rig.sign_in(&slot, Some(&phone.device_id), "/").await;
    let host_cookie = rig.sign_in(&slot, None, "/").await;
    let port = slot.gateway_port;
    let status = |cookie: String| async move { raw(port, &get("/", Some(&cookie))).await.status };

    assert_eq!(status(phone_cookie.clone()).await, 200);
    assert!(revoke_device(rig.dir.path(), &phone.device_id).unwrap());
    assert!(rig.previews.sweep().await);
    assert_eq!(status(phone_cookie).await, 401);
    assert_eq!(status(host_cookie).await, 200);
}

async fn read_head(socket: &mut TcpStream) -> String {
    let mut head = Vec::new();
    let mut byte = [0; 1];

    while !head.ends_with(b"\r\n\r\n") {
        socket.read_exact(&mut byte).await.unwrap();
        head.push(byte[0]);
    }

    String::from_utf8(head).unwrap()
}

async fn cut_within(socket: &mut TcpStream, limit: Duration) -> bool {
    let mut chunk = [0; 512];

    loop {
        match tokio::time::timeout(limit, socket.read(&mut chunk)).await {
            Err(_) => return false,
            Ok(Ok(0) | Err(_)) => return true,
            Ok(Ok(_)) => {}
        }
    }
}

async fn phone_slot(up: &Upstream) -> (Rig, u16, String, String) {
    let rig = Rig::new();
    let phone = mint_device(rig.dir.path(), "phone").unwrap();
    let slot = rig.open(up).await;
    let cookie = rig.sign_in(&slot, Some(&phone.device_id), "/").await;

    (rig, slot.gateway_port, cookie, phone.device_id)
}

#[tokio::test]
async fn a_revoked_devices_open_websocket_is_cut_at_the_next_sweep() {
    let up = Upstream::start(|_| Reply::EchoUpgrade).await;
    let (rig, port, cookie, device) = phone_slot(&up).await;
    let mut socket = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let handshake = format!(
        "GET / HTTP/1.1\r\nhost: 100.64.0.9:9\r\ncookie: {cookie}\r\nconnection: Upgrade\r\n\
         upgrade: websocket\r\norigin: http://100.64.0.9:9\r\nsec-websocket-key: k\r\n\r\n"
    );

    socket.write_all(handshake.as_bytes()).await.unwrap();
    assert!(read_head(&mut socket).await.starts_with("HTTP/1.1 101"));
    assert!(revoke_device(rig.dir.path(), &device).unwrap());
    rig.previews.sweep().await;
    assert!(cut_within(&mut socket, Duration::from_secs(2)).await);
}

#[tokio::test]
async fn a_revoked_devices_streaming_response_is_cut_at_the_next_sweep() {
    let held = b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\nhello\r\n".to_vec();
    let up = Upstream::start(move |_| Reply::Hold(held.clone())).await;
    let (rig, port, cookie, device) = phone_slot(&up).await;
    let mut socket = TcpStream::connect(("127.0.0.1", port)).await.unwrap();

    socket
        .write_all(
            get("/", Some(&cookie))
                .replace("connection: close\r\n", "")
                .as_bytes(),
        )
        .await
        .unwrap();
    assert!(read_head(&mut socket).await.starts_with("HTTP/1.1 200"));
    assert!(revoke_device(rig.dir.path(), &device).unwrap());
    rig.previews.sweep().await;
    assert!(cut_within(&mut socket, Duration::from_secs(2)).await);
}

#[tokio::test]
async fn a_dev_server_process_that_exits_marks_its_slot_stopped() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let opened = rig
        .previews
        .open(rig.chat, found(&up, child.id()))
        .await
        .unwrap();

    child.kill().unwrap();
    child.wait().unwrap();
    rig.previews.sweep().await;

    let slots = rig.previews.list(rig.chat).await;

    assert_eq!(opened.slot.state, SlotState::Running);
    assert_eq!(slots[0].state, SlotState::Stopped);
}

#[tokio::test]
async fn a_live_process_that_no_longer_holds_the_port_stops_the_slot() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let mut child = std::process::Command::new("sleep")
        .arg("30")
        .spawn()
        .unwrap();
    let opened = rig
        .previews
        .open(rig.chat, found(&up, child.id()))
        .await
        .unwrap();
    let cookie = rig.sign_in(&opened.slot, None, "/").await;

    rig.previews.sweep().await;

    let slots = rig.previews.list(rig.chat).await;
    let reply = raw(opened.slot.gateway_port, &get("/", Some(&cookie))).await;

    child.kill().unwrap();
    child.wait().unwrap();
    assert_eq!(slots[0].state, SlotState::Stopped);
    assert_eq!(reply.status, 502);
    assert!(up.heads().is_empty());
}

#[tokio::test]
async fn an_unreadable_listener_table_refuses_forwarding_until_it_reads_again() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();
    let slot = rig.open(&up).await;
    let cookie = rig.sign_in(&slot, None, "/").await;
    let status = || async { raw(slot.gateway_port, &get("/", Some(&cookie))).await.status };

    rig.previews.sweep_with(|_| async { None }).await;

    assert_eq!(status().await, 503);
    assert!(up.heads().is_empty());

    rig.previews.sweep().await;

    assert_eq!(status().await, 200);
}

#[tokio::test]
async fn a_process_that_still_holds_its_port_keeps_its_slot() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let rig = Rig::new();

    rig.open(&up).await;
    rig.previews.sweep().await;

    assert_eq!(
        rig.previews.list(rig.chat).await[0].state,
        SlotState::Running
    );
}
