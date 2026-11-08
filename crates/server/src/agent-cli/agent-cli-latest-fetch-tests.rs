use std::sync::{Arc, Mutex};

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;

type Seen = Arc<Mutex<Vec<String>>>;

/* one canned reply; records paths */
async fn registry(status: u16, body: &'static str) -> (String, Seen) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let seen = Seen::default();
    let log = seen.clone();

    tokio::spawn(async move {
        loop {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut buffer = [0u8; 2048];
            let read = socket.read(&mut buffer).await.unwrap();
            let head = String::from_utf8_lossy(&buffer[..read]).into_owned();
            let path = head.split_whitespace().nth(1).unwrap_or("").to_owned();

            log.lock().unwrap().push(path);

            let reply = format!(
                "HTTP/1.1 {status} X\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );

            socket.write_all(reply.as_bytes()).await.unwrap();
        }
    });

    (url, seen)
}

#[tokio::test]
async fn the_latest_release_is_read_from_the_scoped_package_path() {
    let (url, seen) = registry(200, r#"{"name":"@openai/codex","version":"0.131.0"}"#).await;

    assert_eq!(
        fetch_latest(&url, "@openai/codex").await,
        Some(AgentVersion::new(0, 131, 0))
    );
    assert_eq!(*seen.lock().unwrap(), ["/@openai%2Fcodex/latest"]);
}

#[tokio::test]
async fn a_refusal_a_bad_reply_and_a_prerelease_are_all_unknown() {
    let (missing, _) = registry(404, r#"{"error":"not found"}"#).await;
    let (garbled, _) = registry(200, "not json").await;
    let (beta, _) = registry(200, r#"{"version":"1.0.0-beta.2"}"#).await;

    assert_eq!(fetch_latest(&missing, "pkg").await, None);
    assert_eq!(fetch_latest(&garbled, "pkg").await, None);
    assert_eq!(fetch_latest(&beta, "pkg").await, None);
}

#[tokio::test]
async fn a_registry_nobody_answers_is_unknown_not_an_error() {
    assert_eq!(fetch_latest("http://127.0.0.1:1", "pkg").await, None);
}
