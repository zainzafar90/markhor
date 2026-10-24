use std::net::SocketAddr;
use std::time::Duration;

use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;

const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);

async fn exchange(addr: SocketAddr, raw: String) -> Result<String, String> {
    let mut stream = TcpStream::connect(addr)
        .await
        .map_err(|error| format!("connect {addr}: {error}"))?;

    stream
        .write_all(raw.as_bytes())
        .await
        .map_err(|error| format!("write request: {error}"))?;

    let mut bytes = Vec::new();

    stream
        .read_to_end(&mut bytes)
        .await
        .map_err(|error| format!("read reply: {error}"))?;

    String::from_utf8(bytes).map_err(|error| format!("reply is not UTF-8: {error}"))
}

/* returns the status code and the raw reply */
pub async fn post_json(
    addr: SocketAddr,
    token: &str,
    path: &str,
    body: &str,
) -> Result<(u16, String), String> {
    let raw = format!(
        "POST {path} HTTP/1.1\r\nHost: {addr}\r\nConnection: close\r\nAuthorization: Bearer {token}\r\nContent-Type: application/json\r\nContent-Length: {}\r\n\r\n{body}",
        body.len()
    );
    let reply = tokio::time::timeout(REQUEST_TIMEOUT, exchange(addr, raw))
        .await
        .map_err(|_| format!("POST {path} timed out after {REQUEST_TIMEOUT:?}"))??;
    let status = reply
        .split(' ')
        .nth(1)
        .and_then(|code| code.parse().ok())
        .ok_or_else(|| format!("POST {path}: no status line"))?;

    Ok((status, reply))
}
