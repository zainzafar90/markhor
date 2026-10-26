use std::collections::HashMap;

use crate::preview::scan_parse::SocketRow;

/* enough to walk ancestry and tell a recycled pid from the old one */
#[derive(Debug, Clone)]
pub struct Process {
    pub parent: u32,
    /* empty when only the parent link is known */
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

/* this user's listeners and processes; an error means "unknown", not "none" */
pub async fn read_table() -> Result<Table, String> {
    platform::read_table().await
}

/* a process's environment, NUL separated; None when unreadable */
pub fn read_environment(pid: u32) -> Option<Vec<u8>> {
    platform::read_environment(pid)
}
