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
async fn a_streamed_body_that_grows_past_the_limit_is_cut_off_with_413() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let limits = Limits {
        body: 1024,
        ..Limits::default()
    };
    let (_rig, port, cookie) = signed_in(limits, &up).await;
    let mut socket = TcpStream::connect(("127.0.0.1", port)).await.unwrap();
    let head = format!(
        "POST /up HTTP/1.1\r\nhost: h:1\r\ncookie: {cookie}\r\ntransfer-encoding: chunked\r\n\
         connection: close\r\n\r\n"
    );
    let chunk = format!("{:x}\r\n{}\r\n", 800, "a".repeat(800));

    socket.write_all(head.as_bytes()).await.unwrap();

    for _ in 0..3 {
        if socket.write_all(chunk.as_bytes()).await.is_err() {
            break;
        }
    }

    let mut bytes = Vec::new();
    let _ = tokio::time::timeout(Duration::from_secs(5), socket.read_to_end(&mut bytes)).await;

    assert_eq!(parse(&bytes).status, 413);
}

#[tokio::test]
async fn a_client_that_never_finishes_its_headers_is_closed() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let limits = Limits {
        header: Duration::from_millis(300),
        ..Limits::default()
    };
    let (_rig, port, _cookie) = signed_in(limits, &up).await;
    let mut socket = TcpStream::connect(("127.0.0.1", port)).await.unwrap();

    socket
        .write_all(b"GET / HTTP/1.1\r\nhost: h")
        .await
        .unwrap();

    assert!(closed_within(&mut socket, Duration::from_secs(3)).await);
}

#[tokio::test]
async fn a_dev_server_that_goes_away_reads_stopped_and_a_new_process_on_its_port_is_not_served() {
    let up = Upstream::start(|_| ok("", "x")).await;
    let addr = up.addr;
    let (rig, port, cookie) = signed_in(Limits::default(), &up).await;

    up.task.abort();
    tokio::time::sleep(Duration::from_millis(100)).await;

    let gone = raw(port, &get("/", Some(&cookie))).await;
    let slots = rig.previews.list(rig.chat).await;

    assert_eq!(gone.status, 502);
    assert!(gone.body.contains("stopped"));
    assert_eq!(
        slots[0].state,
        markhor_contract::preview::SlotState::Stopped
    );

    let imposter = tokio::net::TcpListener::bind(addr).await.unwrap();
    let accepted = tokio::spawn(async move { imposter.accept().await.is_ok() });
    let again = raw(port, &get("/", Some(&cookie))).await;

    assert_eq!(again.status, 502);
    assert!(
        tokio::time::timeout(Duration::from_millis(200), accepted)
            .await
            .is_err()
    );
}
