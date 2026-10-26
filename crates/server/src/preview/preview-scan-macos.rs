use std::collections::HashMap;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use crate::preview::scan_parse::{parse_lsof_sockets, procargs_environment};
use crate::preview::scan_table::{Process, Table};

const TOOL_LIMIT: Duration = Duration::from_secs(5);

/* the output of a tool that must not hang the scan */
async fn run(program: &str, args: &[&str]) -> Result<Vec<u8>, String> {
    let mut command = Command::new(program);

    command
        .args(args)
        .env("LC_ALL", "C")
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);

    let output = tokio::time::timeout(TOOL_LIMIT, command.output())
        .await
        .map_err(|_| format!("{program} did not finish in {TOOL_LIMIT:?}"))?
        .map_err(|error| format!("cannot run {program}: {error}"))?;

    Ok(output.stdout)
}

pub async fn read_table() -> Result<Table, String> {
    let uid = unsafe { libc::geteuid() }.to_string();
    /* lsof exits 1 when nothing listens, so its status is not checked */
    let lsof = run(
        "/usr/sbin/lsof",
        &["-nP", "-a", "-u", &uid, "-iTCP", "-sTCP:LISTEN", "-F0pn"],
    )
    .await?;
    let sockets = parse_lsof_sockets(&lsof);

    if sockets.is_empty() {
        return Ok(Table::default());
    }

    let listing = run("/bin/ps", &["-axo", "pid=,ppid=,lstart=,command="]).await?;

    Ok(Table {
        processes: parse_ps(&String::from_utf8_lossy(&listing)),
        sockets,
    })
}

/* "pid ppid Thu Sep 11 16:14:42 2026 command args" */
fn parse_ps(listing: &str) -> HashMap<u32, Process> {
    let mut processes = HashMap::new();

    for line in listing.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() < 8 {
            continue;
        }

        let (Ok(pid), Ok(parent)) = (parts[0].parse::<u32>(), parts[1].parse::<u32>()) else {
            continue;
        };

        processes.insert(
            pid,
            Process {
                parent,
                start: parts[2..7].join(" "),
                args: parts[7..].iter().map(|part| (*part).to_owned()).collect(),
            },
        );
    }

    processes
}

pub fn read_environment(pid: u32) -> Option<Vec<u8>> {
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
    procargs_environment(&buffer)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_process_listing_gives_parent_start_and_arguments() {
        let listing = "  101     1 Thu Sep 11 16:14:42 2026 /usr/bin/node server.js --port 3000\n\
                       bad line\n  102   101 Thu Sep  1 09:00:00 2026 vite\n";
        let processes = parse_ps(listing);
        let first = &processes[&101];

        assert_eq!(first.parent, 1);
        assert_eq!(first.start, "Thu Sep 11 16:14:42 2026");
        assert_eq!(first.args, ["/usr/bin/node", "server.js", "--port", "3000"]);
        assert_eq!(processes[&102].start, "Thu Sep 1 09:00:00 2026");
        assert_eq!(processes.len(), 2);
    }

    #[test]
    fn this_processs_own_environment_is_readable() {
        let environment = read_environment(std::process::id()).unwrap();

        assert!(environment.windows(5).any(|window| window == b"PATH="));
    }
}
