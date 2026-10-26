use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

pub const PROBE_LIMIT: Duration = Duration::from_secs(1);

/* GET / answers an HTTP status line within the limit */
pub async fn answers_http(addr: SocketAddr, limit: Duration) -> bool {
    tokio::time::timeout(limit, async move {
        let mut socket = TcpStream::connect(addr).await.ok()?;
        let request = format!(
            "GET / HTTP/1.1\r\nHost: localhost:{}\r\nConnection: close\r\n\r\n",
            addr.port()
        );

        socket.write_all(request.as_bytes()).await.ok()?;

        let mut prefix = [0; 12];

        socket.read_exact(&mut prefix).await.ok()?;
        is_status_line(&prefix).then_some(())
    })
    .await
    .is_ok_and(|answered| answered.is_some())
}

fn is_status_line(prefix: &[u8; 12]) -> bool {
    let version = &prefix[..9];
    let status = std::str::from_utf8(&prefix[9..])
        .ok()
        .and_then(|text| text.parse::<u16>().ok());

    (version == b"HTTP/1.1 " || version == b"HTTP/1.0 ")
        && status.is_some_and(|code| (100..600).contains(&code))
}

/* a TCP connect only; for a port a person named */
pub async fn accepts_connection(addr: SocketAddr, limit: Duration) -> bool {
    tokio::time::timeout(limit, TcpStream::connect(addr))
        .await
        .is_ok_and(|connected| connected.is_ok())
}

#[cfg(test)]
mod tests {
    use tokio::net::TcpListener;

    use super::*;

    async fn serve_once(reply: &'static [u8]) -> SocketAddr {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut request = [0; 64];

            let _ = socket.read(&mut request).await;
            let _ = socket.write_all(reply).await;
            tokio::time::sleep(Duration::from_secs(2)).await;
        });

        addr
    }

    #[tokio::test]
    async fn a_dev_server_that_answers_http_counts() {
        let addr = serve_once(b"HTTP/1.1 200 OK\r\n\r\n").await;

        assert!(answers_http(addr, PROBE_LIMIT).await);
    }

    #[tokio::test]
    async fn a_redirect_or_an_error_status_still_counts_as_http() {
        let addr = serve_once(b"HTTP/1.0 404 Not Found\r\n\r\n").await;

        assert!(answers_http(addr, PROBE_LIMIT).await);
    }

    #[tokio::test]
    async fn a_listener_that_speaks_something_else_does_not_count() {
        let addr = serve_once(b"SSH-2.0-OpenSSH_9.0\r\n").await;

        assert!(!answers_http(addr, PROBE_LIMIT).await);
    }

    #[tokio::test]
    async fn a_listener_that_never_answers_does_not_count_within_the_limit() {
        let addr = serve_once(b"").await;
        let started = std::time::Instant::now();

        assert!(!answers_http(addr, Duration::from_millis(200)).await);
        assert!(started.elapsed() < Duration::from_secs(1));
    }

    #[tokio::test]
    async fn a_closed_port_does_not_count() {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();

        drop(listener);

        assert!(!answers_http(addr, PROBE_LIMIT).await);
        assert!(!accepts_connection(addr, PROBE_LIMIT).await);
    }
}
