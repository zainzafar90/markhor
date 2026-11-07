use std::collections::HashMap;
use std::process::Stdio;
use std::time::Duration;

use tokio::sync::OwnedSemaphorePermit;

use crate::preview::scan_netstat::parse_netstat;
use crate::preview::scan_parse::{SocketRow, procargs_arguments, procargs_environment};
use crate::preview::scan_table::{Process, Table};
use crate::process::bsd_info::bsd_info;
use crate::process::group_run::group_command;

const NETSTAT_LIMIT: Duration = Duration::from_secs(5);
const MAX_DEPTH: usize = 64;

async fn netstat() -> Result<String, String> {
    let mut command = group_command("/usr/sbin/netstat");

    command.args(["-anv", "-p", "tcp"]).stderr(Stdio::null());

    let output = tokio::time::timeout(NETSTAT_LIMIT, command.output())
        .await
        .map_err(|_| format!("netstat did not finish in {NETSTAT_LIMIT:?}"))?
        .map_err(|error| format!("cannot run netstat: {error}"))?;

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub async fn read_table() -> Result<Table, String> {
    let sockets = parse_netstat(&netstat().await?)?;
    /* SAFETY: geteuid has no preconditions */
    let uid = unsafe { libc::geteuid() };
    let mut processes = HashMap::new();

    for row in &sockets {
        learn(&mut processes, row.pid, uid);
    }

    Ok(Table { processes, sockets })
}

/* every listener, whoever owns it; newcomers must show */
pub async fn read_listening(
    _pids: &[u32],
    _scan: OwnedSemaphorePermit,
) -> Result<Vec<SocketRow>, String> {
    parse_netstat(&netstat().await?)
}

/* ancestors keep only their parent link */
fn learn(processes: &mut HashMap<u32, Process>, listener: u32, uid: u32) {
    let mut at = listener;

    for depth in 0..MAX_DEPTH {
        if at <= 1 || (depth > 0 && processes.contains_key(&at)) {
            return;
        }

        let Some(info) = bsd_info(at)
            .ok()
            .flatten()
            .filter(|info| info.pbi_uid == uid)
        else {
            return;
        };
        let args = match depth {
            0 => arguments_of(at),
            _ => Vec::new(),
        };

        processes.insert(
            at,
            Process {
                parent: info.pbi_ppid,
                start: format!("{}.{:06}", info.pbi_start_tvsec, info.pbi_start_tvusec),
                args,
            },
        );

        if info.pbi_ppid == at {
            return;
        }

        at = info.pbi_ppid;
    }
}

fn read_procargs(pid: u32) -> Option<Vec<u8>> {
    let mut argmax: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    let mut mib = [libc::CTL_KERN, libc::KERN_ARGMAX];
    /* SAFETY: mib and out pointers outlive the call */
    let asked = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            2,
            (&raw mut argmax).cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };

    if asked != 0 || argmax <= 0 {
        return None;
    }

    let mut buffer = vec![0u8; usize::try_from(argmax).ok()?];
    let mut size = buffer.len();
    let mut mib = [
        libc::CTL_KERN,
        libc::KERN_PROCARGS2,
        libc::c_int::try_from(pid).ok()?,
    ];
    /* SAFETY: buffer and size describe one allocation */
    let read = unsafe {
        libc::sysctl(
            mib.as_mut_ptr(),
            3,
            buffer.as_mut_ptr().cast(),
            &mut size,
            std::ptr::null_mut(),
            0,
        )
    };

    if read != 0 {
        return None;
    }

    buffer.truncate(size);
    Some(buffer)
}

fn arguments_of(pid: u32) -> Vec<String> {
    read_procargs(pid)
        .and_then(|buffer| procargs_arguments(&buffer))
        .unwrap_or_default()
}

pub fn read_environment(pid: u32) -> Option<Vec<u8>> {
    procargs_environment(&read_procargs(pid)?)
}

#[cfg(test)]
#[path = "preview-scan-macos-tests.rs"]
mod tests;
