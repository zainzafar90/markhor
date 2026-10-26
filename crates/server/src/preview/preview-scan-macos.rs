use std::collections::HashMap;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use crate::preview::scan_netstat::parse_netstat;
use crate::preview::scan_parse::{procargs_arguments, procargs_environment};
use crate::preview::scan_table::{Process, Table};

const NETSTAT_LIMIT: Duration = Duration::from_secs(5);
const MAX_DEPTH: usize = 64;

async fn netstat() -> Result<String, String> {
    let mut command = Command::new("/usr/sbin/netstat");

    command
        .args(["-anv", "-p", "tcp"])
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);

    let output = tokio::time::timeout(NETSTAT_LIMIT, command.output())
        .await
        .map_err(|_| format!("netstat did not finish in {NETSTAT_LIMIT:?}"))?
        .map_err(|error| format!("cannot run netstat: {error}"))?;

    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub async fn read_table() -> Result<Table, String> {
    let sockets = parse_netstat(&netstat().await?)?;
    let uid = unsafe { libc::geteuid() };
    let mut processes = HashMap::new();

    for row in &sockets {
        learn(&mut processes, row.pid, uid);
    }

    Ok(Table { processes, sockets })
}

/* ancestors keep only their parent link */
fn learn(processes: &mut HashMap<u32, Process>, listener: u32, uid: u32) {
    let mut at = listener;

    for depth in 0..MAX_DEPTH {
        if at <= 1 || (depth > 0 && processes.contains_key(&at)) {
            return;
        }

        let Some(info) = bsd_info(at).filter(|info| info.pbi_uid == uid) else {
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

fn bsd_info(pid: u32) -> Option<libc::proc_bsdinfo> {
    let mut info: libc::proc_bsdinfo = unsafe { std::mem::zeroed() };
    let size = libc::c_int::try_from(std::mem::size_of::<libc::proc_bsdinfo>()).ok()?;
    let got = unsafe {
        libc::proc_pidinfo(
            libc::c_int::try_from(pid).ok()?,
            libc::PROC_PIDTBSDINFO,
            0,
            (&raw mut info).cast(),
            size,
        )
    };

    (got == size).then_some(info)
}

fn read_procargs(pid: u32) -> Option<Vec<u8>> {
    let mut argmax: libc::c_int = 0;
    let mut size = std::mem::size_of::<libc::c_int>();
    let mut mib = [libc::CTL_KERN, libc::KERN_ARGMAX];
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
