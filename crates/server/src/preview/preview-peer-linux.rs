use std::collections::HashSet;
use std::fs;
use std::net::SocketAddr;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use super::Seen;
use crate::preview::peer_parse::{accepted_inodes, live_parent_of_stat};
use crate::preview::scan_parse::{required_table_text, table_text};

fn accepted(ours: SocketAddr, upstream: SocketAddr) -> Result<HashSet<String>, String> {
    let v4 = required_table_text("/proc/net/tcp", fs::read_to_string("/proc/net/tcp"))?;
    let mut inodes: HashSet<String> = accepted_inodes(&v4, false, ours, upstream)
        .into_iter()
        .collect();

    /* only a kernel without IPv6 lacks this one */
    if let Some(v6) = table_text("/proc/net/tcp6", fs::read_to_string("/proc/net/tcp6"))? {
        inodes.extend(accepted_inodes(&v6, true, ours, upstream));
    }

    Ok(inodes)
}

/* gone holds nothing; unreadable fails closed */
fn holds_any(pid: u32, inodes: &HashSet<String>) -> Result<bool, String> {
    let entries = match fs::read_dir(format!("/proc/{pid}/fd")) {
        Ok(entries) => entries,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(format!("cannot inspect process {pid}: {error}")),
    };

    for entry in entries {
        let link = match entry.and_then(|each| fs::read_link(each.path())) {
            Ok(link) => link.to_string_lossy().into_owned(),
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => continue,
            Err(error) => return Err(format!("cannot inspect process {pid}: {error}")),
        };
        let inode = link
            .strip_prefix("socket:[")
            .and_then(|rest| rest.strip_suffix(']'));

        if inode.is_some_and(|inode| inodes.contains(inode)) {
            return Ok(true);
        }
    }

    Ok(false)
}

fn children(pid: u32) -> Result<Vec<u32>, String> {
    /* SAFETY: geteuid has no preconditions */
    let uid = unsafe { libc::geteuid() };
    let entries = fs::read_dir("/proc").map_err(|error| format!("cannot read /proc: {error}"))?;
    let mut found = Vec::new();

    for entry in entries.flatten() {
        let Ok(child) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };

        if !fs::metadata(entry.path()).is_ok_and(|meta| meta.uid() == uid) {
            continue;
        }

        let parent = fs::read_to_string(Path::new("/proc").join(child.to_string()).join("stat"))
            .ok()
            .and_then(|stat| live_parent_of_stat(&stat));

        if parent == Some(pid) {
            found.push(child);
        }
    }

    Ok(found)
}

/* held by approved process or its child */
pub fn peer_held(pid: u32, ours: SocketAddr, upstream: SocketAddr) -> Result<Seen, String> {
    let inodes = accepted(ours, upstream)?;

    if inodes.is_empty() {
        return Ok(Seen::Absent);
    }

    if holds_any(pid, &inodes)? {
        return Ok(Seen::Held);
    }

    for child in children(pid)? {
        if holds_any(child, &inodes)? {
            return Ok(Seen::Held);
        }
    }

    /* inode 0: connected, never accepted */
    match inodes.contains("0") {
        true => Ok(Seen::Queued),
        false => Ok(Seen::Absent),
    }
}
