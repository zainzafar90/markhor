use std::collections::HashMap;
use std::fs;
use std::net::IpAddr;
use std::os::unix::fs::MetadataExt;

use tokio::sync::OwnedSemaphorePermit;

use crate::preview::scan_parse::{SocketRow, proc_net_row, required_table_text, table_text};
use crate::preview::scan_table::{Process, Table};
use crate::process::marker::read_start_marker;

fn listening_inodes() -> Result<HashMap<String, (u16, Vec<IpAddr>)>, String> {
    let mut found = HashMap::new();
    let v4 = required_table_text("/proc/net/tcp", fs::read_to_string("/proc/net/tcp"))?;

    add_listeners(&mut found, &v4, false);

    /* only a kernel without IPv6 lacks this one */
    if let Some(v6) = table_text("/proc/net/tcp6", fs::read_to_string("/proc/net/tcp6"))? {
        add_listeners(&mut found, &v6, true);
    }

    Ok(found)
}

fn add_listeners(found: &mut HashMap<String, (u16, Vec<IpAddr>)>, text: &str, ipv6: bool) {
    for line in text.lines().skip(1) {
        let columns: Vec<&str> = line.split_whitespace().collect();

        if columns.len() <= 9 || columns[3] != "0A" {
            continue;
        }

        if let Some(row) = proc_net_row(columns[1], ipv6) {
            found.insert(columns[9].to_owned(), row);
        }
    }
}

fn try_socket_inodes(pid_dir: &std::path::Path) -> std::io::Result<Vec<String>> {
    let mut inodes = Vec::new();

    for fd in fs::read_dir(pid_dir.join("fd"))? {
        let link = match fs::read_link(fd?.path()) {
            Ok(link) => link.to_string_lossy().into_owned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(error),
        };

        if let Some(inode) = link
            .strip_prefix("socket:[")
            .and_then(|rest| rest.strip_suffix(']'))
        {
            inodes.push(inode.to_owned());
        }
    }

    Ok(inodes)
}

/* discovery skips a process it cannot read */
fn socket_inodes(pid_dir: &std::path::Path) -> Vec<String> {
    try_socket_inodes(pid_dir).unwrap_or_default()
}

fn read_process(pid_dir: &std::path::Path, pid: u32) -> Option<Process> {
    let stat = fs::read_to_string(pid_dir.join("stat")).ok()?;
    let (_, tail) = stat.rsplit_once(") ")?;
    let parent = tail.split_whitespace().nth(1)?.parse().ok()?;
    let start = read_start_marker(pid).ok()??;
    let args = fs::read(pid_dir.join("cmdline"))
        .unwrap_or_default()
        .split(|byte| *byte == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect();

    Some(Process {
        parent,
        start,
        args,
    })
}

fn read_blocking() -> Result<Table, String> {
    let listening = listening_inodes()?;
    let uid = unsafe { libc::geteuid() };
    let mut table = Table::default();
    let entries = fs::read_dir("/proc").map_err(|error| format!("cannot read /proc: {error}"))?;

    for entry in entries.flatten() {
        let Ok(pid) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        let dir = entry.path();

        if !fs::metadata(&dir).is_ok_and(|meta| meta.uid() == uid) {
            continue;
        }

        let Some(process) = read_process(&dir, pid) else {
            continue;
        };

        table.processes.insert(pid, process);

        for inode in socket_inodes(&dir) {
            if let Some((port, hosts)) = listening.get(&inode) {
                table.sockets.push(SocketRow {
                    pid,
                    port: *port,
                    hosts: hosts.clone(),
                });
            }
        }
    }

    Ok(table)
}

pub async fn read_table() -> Result<Table, String> {
    tokio::task::spawn_blocking(read_blocking)
        .await
        .map_err(|error| format!("the process scan stopped: {error}"))?
}

/* a pid we cannot inspect is an error, not "no listener"; a pid that is gone owns nothing */
fn read_listening_blocking(pids: &[u32]) -> Result<Vec<SocketRow>, String> {
    let listening = listening_inodes()?;
    let mut owners: HashMap<String, u32> = HashMap::new();

    for pid in pids {
        match try_socket_inodes(&std::path::PathBuf::from(format!("/proc/{pid}"))) {
            Ok(inodes) => owners.extend(inodes.into_iter().map(|inode| (inode, *pid))),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => return Err(format!("cannot inspect process {pid}: {error}")),
        }
    }

    /* pid 0: a listener of some process we did not ask about */
    Ok(listening
        .into_iter()
        .map(|(inode, (port, hosts))| SocketRow {
            pid: owners.get(&inode).copied().unwrap_or(0),
            port,
            hosts,
        })
        .collect())
}

pub async fn read_listening(
    pids: &[u32],
    scan: OwnedSemaphorePermit,
) -> Result<Vec<SocketRow>, String> {
    let pids = pids.to_vec();

    tokio::task::spawn_blocking(move || {
        let _scan = scan;

        read_listening_blocking(&pids)
    })
    .await
    .map_err(|error| format!("the socket scan stopped: {error}"))?
}

pub fn read_environment(pid: u32) -> Option<Vec<u8>> {
    fs::read(format!("/proc/{pid}/environ")).ok()
}
