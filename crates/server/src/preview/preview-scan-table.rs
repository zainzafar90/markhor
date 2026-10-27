use std::collections::HashMap;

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

/* only these processes' listeners; no ancestor or argument reads */
pub async fn read_listening(pids: &[u32]) -> Result<Vec<SocketRow>, String> {
    platform::read_listening(pids).await
}

pub fn read_environment(pid: u32) -> Option<Vec<u8>> {
    platform::read_environment(pid)
}
