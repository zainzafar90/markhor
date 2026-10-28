#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::oneshot;

use super::*;

/* answers once, keeps the connection open, reports when the client closes it */
async fn keep_alive_server() -> (String, oneshot::Receiver<()>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/", listener.local_addr().unwrap());
    let (closed, wait) = oneshot::channel();

    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buffer = [0_u8; 1024];

        assert!(socket.read(&mut buffer).await.unwrap() > 0);
        socket
            .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n")
            .await
            .unwrap();

        while socket.read(&mut buffer).await.unwrap_or(0) > 0 {}

        let _ = closed.send(());
    });

    (url, wait)
}

#[tokio::test]
async fn an_idle_connection_is_closed_after_the_idle_window() {
    let (url, closed) = keep_alive_server().await;
    let client = PeerClient::with_pool_idle(Duration::from_millis(100));
    let request = Request::get(&url).body(Body::empty()).unwrap();
    let reply = client.send(request, Duration::from_secs(5)).await.unwrap();

    assert_eq!(reply.status(), 200);
    drop(reply);

    let ended = tokio::time::timeout(Duration::from_secs(3), closed).await;

    assert!(ended.is_ok(), "the idle connection was never closed");
}
