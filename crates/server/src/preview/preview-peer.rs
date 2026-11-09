use std::net::SocketAddr;
use std::time::Duration;

#[cfg(target_os = "macos")]
#[path = "preview-peer-macos.rs"]
mod platform;

#[cfg(target_os = "linux")]
#[path = "preview-peer-linux.rs"]
mod platform;

const READ_LIMIT: Duration = Duration::from_secs(2);
const ACCEPT_LIMIT: Duration = Duration::from_secs(1);
const ACCEPT_STEP: Duration = Duration::from_millis(25);

#[derive(Debug, PartialEq, Eq)]
enum Seen {
    Held,
    Absent,
    Queued,
}

/* a busy accept loop owns no socket yet, so wait */
pub async fn peer_held(pid: u32, ours: SocketAddr, upstream: SocketAddr) -> Option<bool> {
    let deadline = tokio::time::Instant::now() + ACCEPT_LIMIT;

    loop {
        match read_peer(pid, ours, upstream).await? {
            Seen::Held => return Some(true),
            Seen::Absent => return Some(false),
            Seen::Queued if tokio::time::Instant::now() < deadline => {
                tokio::time::sleep(ACCEPT_STEP).await;
            }
            Seen::Queued => {
                tracing::warn!("the approved server is slow to accept; try again");

                return None;
            }
        }
    }
}

/* None: unreadable, so the caller refuses to forward */
async fn read_peer(pid: u32, ours: SocketAddr, upstream: SocketAddr) -> Option<Seen> {
    let read = tokio::task::spawn_blocking(move || platform::peer_held(pid, ours, upstream));

    match tokio::time::timeout(READ_LIMIT, read).await {
        Ok(Ok(Ok(seen))) => Some(seen),
        Ok(Ok(Err(error))) => {
            tracing::warn!(%error, "cannot read the connection's peer; previews are not forwarded");
            None
        }
        Ok(Err(error)) => {
            tracing::warn!(%error, "the peer read stopped; previews are not forwarded");
            None
        }
        Err(_) => {
            tracing::warn!("the peer read was slow; previews are not forwarded");
            None
        }
    }
}

#[cfg(test)]
#[path = "preview-peer-tests.rs"]
mod tests;
