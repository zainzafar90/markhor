use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

use super::*;

/* answers once; returns the request */
async fn listener(status: &'static str) -> (u16, tokio::task::JoinHandle<String>) {
    let socket = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = socket.local_addr().unwrap().port();
    let seen = tokio::spawn(async move {
        let (mut stream, _) = socket.accept().await.unwrap();
        let mut buffer = vec![0; 2048];
        let read = stream.read(&mut buffer).await.unwrap();

        stream
            .write_all(format!("{status}\r\nContent-Length: 0\r\n\r\n").as_bytes())
            .await
            .unwrap();

        String::from_utf8_lossy(&buffer[..read]).into_owned()
    });

    (port, seen)
}

#[tokio::test]
async fn the_response_goes_to_the_agents_listener_as_one_get() {
    let (port, seen) = listener("HTTP/1.1 200 OK").await;
    let callback = Callback {
        port,
        target: "/?state=s&code=c".to_owned(),
    };

    assert_eq!(forward(&callback).await, Ok(()));

    let request = seen.await.unwrap();

    assert!(
        request.starts_with("GET /?state=s&code=c HTTP/1.1\r\n"),
        "{request}"
    );
    assert!(request.contains(&format!("Host: 127.0.0.1:{port}\r\n")));
}

#[tokio::test]
async fn a_refusing_listener_or_a_closed_port_is_a_failed_delivery() {
    let (port, _seen) = listener("HTTP/1.1 500 Oops").await;
    let target = "/?state=s&code=c".to_owned();

    assert_eq!(
        forward(&Callback {
            port,
            target: target.clone()
        })
        .await,
        Err(ForwardError::Failed)
    );

    let closed = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = closed.local_addr().unwrap().port();

    drop(closed);

    assert_eq!(
        forward(&Callback { port, target }).await,
        Err(ForwardError::Failed)
    );
}

#[test]
fn only_a_2xx_status_line_counts() {
    assert!(is_success("HTTP/1.1 204 No Content\r\n"));
    assert!(!is_success("HTTP/1.1 302 Found\r\n"));
    assert!(!is_success("garbage"));
    assert!(!is_success(""));
}
