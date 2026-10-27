use std::collections::HashMap;
use std::sync::{Arc, LazyLock};
use std::time::Duration;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

use crate::preview::scan_parse::SocketRow;

#[derive(Debug, Clone)]
pub struct Process {
    pub parent: u32,
    pub start: String,
    pub args: Vec<String>,
}

#[derive(Debug, Default)]
pub struct Table {
    pub processes: HashMap<u32, Process>,
    pub sockets: Vec<SocketRow>,
}

#[cfg(target_os = "macos")]
#[path = "preview-scan-macos.rs"]
mod platform;

#[cfg(target_os = "linux")]
#[path = "preview-scan-linux.rs"]
mod platform;

pub async fn read_table() -> Result<Table, String> {
    platform::read_table().await
}

/* scans past these wait, then fail closed */
const MAX_SCANS: usize = 4;
const ADMIT_WAIT: Duration = Duration::from_secs(1);

static SCANS: LazyLock<Arc<Semaphore>> = LazyLock::new(|| Arc::new(Semaphore::new(MAX_SCANS)));

/* the permit lives until the blocking scan itself ends */
pub async fn admit_scan(
    gate: &Arc<Semaphore>,
    wait: Duration,
) -> Result<OwnedSemaphorePermit, String> {
    match tokio::time::timeout(wait, gate.clone().acquire_owned()).await {
        Ok(Ok(permit)) => Ok(permit),
        Ok(Err(error)) => Err(format!("the scan gate closed: {error}")),
        Err(_) => Err("too many listener scans are running".to_owned()),
    }
}

/* only these processes' listeners; no ancestor or argument reads */
pub async fn read_listening(pids: &[u32]) -> Result<Vec<SocketRow>, String> {
    let permit = admit_scan(&SCANS, ADMIT_WAIT).await?;

    platform::read_listening(pids, permit).await
}

pub fn read_environment(pid: u32) -> Option<Vec<u8>> {
    platform::read_environment(pid)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn scans_past_the_limit_fail_closed_until_one_ends() {
        let gate = Arc::new(Semaphore::new(1));
        let running = admit_scan(&gate, Duration::from_millis(50)).await.unwrap();

        assert!(admit_scan(&gate, Duration::from_millis(50)).await.is_err());

        drop(running);

        assert!(admit_scan(&gate, Duration::from_millis(50)).await.is_ok());
    }
}
