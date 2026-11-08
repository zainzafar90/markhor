/* ported from T3 Code (MIT): apps/server/src/provider/antigravityCallback.ts */
use std::io;
use std::time::Duration;

use markhor_adapter_acp::Callback;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::TcpStream;
use tokio::time::timeout;

const DELIVER_WITHIN: Duration = Duration::from_secs(10);
const STATUS_LINE_CAP: u64 = 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ForwardError {
    Failed,
    TimedOut,
}

/* one GET, no redirects, loopback only */
pub async fn forward(callback: &Callback) -> Result<(), ForwardError> {
    match timeout(DELIVER_WITHIN, deliver(callback)).await {
        Ok(Ok(true)) => Ok(()),
        Ok(Ok(false)) => Err(ForwardError::Failed),
        Ok(Err(error)) => {
            tracing::warn!(class = ?error.kind(), "Antigravity callback not delivered");

            Err(ForwardError::Failed)
        }
        Err(_) => Err(ForwardError::TimedOut),
    }
}

/* true for a 2xx status */
async fn deliver(callback: &Callback) -> io::Result<bool> {
    let mut stream = TcpStream::connect(("127.0.0.1", callback.port)).await?;
    let request = format!(
        "GET {} HTTP/1.1\r\nHost: 127.0.0.1:{}\r\nConnection: close\r\n\r\n",
        callback.target, callback.port
    );

    stream.write_all(request.as_bytes()).await?;

    let mut status = String::new();

    BufReader::new((&mut stream).take(STATUS_LINE_CAP))
        .read_line(&mut status)
        .await?;

    Ok(is_success(&status))
}

fn is_success(status_line: &str) -> bool {
    let mut parts = status_line.split_whitespace();
    let version = parts.next().is_some_and(|text| text.starts_with("HTTP/1."));

    version
        && parts
            .next()
            .is_some_and(|code| code.starts_with('2') && code.len() == 3)
}

#[cfg(test)]
#[path = "antigravity-callback-tests.rs"]
mod tests;
