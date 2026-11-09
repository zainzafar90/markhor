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

/* busy accept loop owns no socket; wait */
pub async fn peer_held(pid: u32, ours: SocketAddr, upstream: SocketAddr) -> Option<bool> {
    settle(|| read_peer(pid, ours, upstream)).await
}

/* a scan can miss an accepting socket */
async fn settle<Read, Reading>(mut read: Read) -> Option<bool>
where
    Read: FnMut() -> Reading,
    Reading: Future<Output = Option<Seen>>,
{
    let deadline = tokio::time::Instant::now() + ACCEPT_LIMIT;

    loop {
        let late = tokio::time::Instant::now() >= deadline;

        match read().await? {
            Seen::Held => return Some(true),
            Seen::Absent if late => return Some(false),
            Seen::Queued if late => {
                tracing::warn!("the approved server is slow to accept; try again");

                return None;
            }
            Seen::Absent | Seen::Queued => tokio::time::sleep(ACCEPT_STEP).await,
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
