use std::collections::HashMap;
use std::fs;
use std::net::IpAddr;
use std::os::unix::fs::MetadataExt;

use crate::preview::scan_parse::{SocketRow, proc_net_row};
use crate::preview::scan_table::{Process, Table};
use crate::process::marker::read_start_marker;

fn listening_inodes() -> Result<HashMap<String, (u16, Vec<IpAddr>)>, String> {
    let mut found = HashMap::new();
    let mut tables = 0;

    for (file, ipv6) in [("/proc/net/tcp", false), ("/proc/net/tcp6", true)] {
        let Ok(text) = fs::read_to_string(file) else {
            continue;
        };

        tables += 1;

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

    match tables {
        0 => Err("cannot read /proc/net/tcp".to_owned()),
        _ => Ok(found),
    }
}

fn socket_inodes(pid_dir: &std::path::Path) -> Vec<String> {
    let Ok(fds) = fs::read_dir(pid_dir.join("fd")) else {
        return Vec::new();
    };

    fds.flatten()
        .filter_map(|fd| fs::read_link(fd.path()).ok())
        .filter_map(|link| {
            let link = link.to_string_lossy().into_owned();

            link.strip_prefix("socket:[")?
                .strip_suffix(']')
                .map(str::to_owned)
        })
        .collect()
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

fn read_listening_blocking(pids: &[u32]) -> Result<Vec<SocketRow>, String> {
    let listening = listening_inodes()?;
    let mut rows = Vec::new();

    for pid in pids {
        for inode in socket_inodes(&std::path::PathBuf::from(format!("/proc/{pid}"))) {
            if let Some((port, hosts)) = listening.get(&inode) {
                rows.push(SocketRow {
                    pid: *pid,
                    port: *port,
                    hosts: hosts.clone(),
                });
            }
        }
    }

    Ok(rows)
}

pub async fn read_listening(pids: &[u32]) -> Result<Vec<SocketRow>, String> {
    let pids = pids.to_vec();

    tokio::task::spawn_blocking(move || read_listening_blocking(&pids))
        .await
        .map_err(|error| format!("the socket scan stopped: {error}"))?
}

pub fn read_environment(pid: u32) -> Option<Vec<u8>> {
    fs::read(format!("/proc/{pid}/environ")).ok()
}
