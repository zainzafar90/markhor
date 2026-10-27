use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

use super::test_raw::*;
use super::test_rig::*;
use crate::access::device_store::{mint_device, revoke_device};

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
async fn a_revoked_devices_request_waiting_for_the_dev_server_is_answered_signed_out() {
    let up = Upstream::start(|_| Reply::Hold(Vec::new())).await;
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
    wait_for_head(&up).await;
    assert!(revoke_device(rig.dir.path(), &device).unwrap());
    rig.previews.sweep().await;

    let answer = tokio::time::timeout(Duration::from_secs(2), read_head(&mut socket)).await;

    assert!(answer.unwrap().starts_with("HTTP/1.1 401"));
}

#[tokio::test]
async fn a_revoked_devices_upload_stops_reaching_the_dev_server() {
    let total = Arc::new(AtomicUsize::new(0));
    let counted = total.clone();
    let up = Upstream::start(move |_| Reply::Count(counted.clone())).await;
    let (rig, port, cookie, device) = phone_slot(&up).await;
    let mut socket = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let head = format!(
        "POST /up HTTP/1.1\r\nhost: 100.64.0.9:9\r\ncookie: {cookie}\r\ncontent-length: 100000\r\n\r\n"
    );

    socket.write_all(head.as_bytes()).await.unwrap();
    socket.write_all(&[b'a'; 1000]).await.unwrap();
    wait_for_head(&up).await;
    tokio::time::sleep(Duration::from_millis(200)).await;
    assert!(revoke_device(rig.dir.path(), &device).unwrap());
    rig.previews.sweep().await;
    tokio::time::sleep(Duration::from_millis(200)).await;

    let before = total.load(Ordering::SeqCst);

    /* the browser keeps sending; none of it may follow the revoked session */
    let _ = socket.write_all(&[b'a'; 5000]).await;
    tokio::time::sleep(Duration::from_millis(300)).await;

    assert!(total.load(Ordering::SeqCst) < before + 5000);
}

async fn wait_for_head(up: &Upstream) {
    for _ in 0..100 {
        if !up.heads().is_empty() {
            return;
        }

        tokio::time::sleep(Duration::from_millis(20)).await;
    }

    panic!("the dev server never saw the request");
}
