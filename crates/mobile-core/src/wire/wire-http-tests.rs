use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;
use crate::wire::wire_result::{Failure, decode_reply};

async fn serve_once(response: Vec<u8>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let origin = format!("http://{}", listener.local_addr().unwrap());

    tokio::spawn(async move {
        let (mut socket, _) = listener.accept().await.unwrap();
        let mut buffer = [0u8; 4096];

        let _ = socket.read(&mut buffer).await;
        let _ = socket.write_all(&response).await;
        let _ = socket.shutdown().await;
    });

    origin
}

async fn status_for(response: Vec<u8>) -> Result<Failure, String> {
    let origin = serve_once(response).await;
    let transport = HttpTransport::new(build_client("test").unwrap(), origin, "tok".into());
    let reply = transport
        .send(&Request::get("/v1/conversations".into()))
        .await?;

    Ok(decode_reply::<serde_json::Value>(&reply).unwrap_err())
}

#[tokio::test]
async fn an_empty_401_is_unauthorized() {
    let reply = b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 0\r\n\r\n".to_vec();

    assert_eq!(status_for(reply).await.unwrap(), Failure::Unauthorized);
}

#[tokio::test]
async fn a_malformed_401_is_unauthorized() {
    let reply = b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 6\r\n\r\n<html>".to_vec();

    assert_eq!(status_for(reply).await.unwrap(), Failure::Unauthorized);
}

#[tokio::test]
async fn an_oversized_401_is_unauthorized_without_reading_it() {
    let reply = b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 99999999999\r\n\r\npartial".to_vec();

    assert_eq!(status_for(reply).await.unwrap(), Failure::Unauthorized);
}

#[tokio::test]
async fn an_interrupted_401_is_unauthorized() {
    let reply = b"HTTP/1.1 401 Unauthorized\r\nContent-Length: 500\r\n\r\n{\"er".to_vec();

    assert_eq!(status_for(reply).await.unwrap(), Failure::Unauthorized);
}

#[tokio::test]
async fn a_torn_500_is_an_unknown_outcome_not_unauthorized() {
    let reply = b"HTTP/1.1 500 Oops\r\nContent-Length: 500\r\n\r\n{\"er".to_vec();

    assert!(status_for(reply).await.is_err());
}

#[test]
fn accept_names_both_spellings_for_old_and_new_servers() {
    for param in ["markhor-worktrees=1", "zenro-worktrees=1"] {
        assert!(
            ACCEPT_JSON.contains(param) && ACCEPT_STREAM.contains(param),
            "{param}"
        );
    }

    for param in ["markhor-summary=1", "zenro-summary=1"] {
        assert!(ACCEPT_JSON.contains(param), "{param}");
    }
}
