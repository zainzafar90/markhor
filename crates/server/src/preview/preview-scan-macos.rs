use std::collections::HashMap;
use std::process::Stdio;
use std::time::Duration;

use tokio::process::Command;

use crate::preview::scan_netstat::parse_netstat;
use crate::preview::scan_parse::procargs_environment;
use crate::preview::scan_table::{Process, Table};

const TOOL_LIMIT: Duration = Duration::from_secs(5);

/* the output of a tool that must not hang the scan; its exit status is not read */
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

/* netstat names the listeners at a tenth of lsof's cpu; ps then fills in only those */
pub async fn read_table() -> Result<Table, String> {
    let netstat = run("/usr/sbin/netstat", &["-anv", "-p", "tcp"]).await?;
    let sockets = parse_netstat(&String::from_utf8_lossy(&netstat))?;

    if sockets.is_empty() {
        return Ok(Table::default());
    }

    let tree = run("/bin/ps", &["-axo", "pid=,ppid=,uid="]).await?;
    let mut processes = parse_tree(&String::from_utf8_lossy(&tree), unsafe { libc::geteuid() });
    let mut pids: Vec<u32> = sockets
        .iter()
        .map(|row| row.pid)
        .filter(|pid| processes.contains_key(pid))
        .collect();

    pids.sort_unstable();
    pids.dedup();

    if !pids.is_empty() {
        let list = pids
            .iter()
            .map(u32::to_string)
            .collect::<Vec<_>>()
            .join(",");
        let detail = run("/bin/ps", &["-o", "pid=,lstart=,command=", "-p", &list]).await?;

        add_detail(&mut processes, &String::from_utf8_lossy(&detail));
    }

    Ok(Table { processes, sockets })
}

/* every process's parent, so a scrubbed environment can still be traced to its launcher */
fn parse_tree(listing: &str, uid: u32) -> HashMap<u32, Process> {
    let mut processes = HashMap::new();

    for line in listing.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();
        let [pid, parent, owner] = parts.as_slice() else {
            continue;
        };
        let (Ok(pid), Ok(parent), Ok(owner)) = (
            pid.parse::<u32>(),
            parent.parse::<u32>(),
            owner.parse::<u32>(),
        ) else {
            continue;
        };

        /* another user's process is neither read nor offered */
        if owner == uid {
            processes.insert(
                pid,
                Process {
                    parent,
                    start: String::new(),
                    args: Vec::new(),
                },
            );
        }
    }

    processes
}

/* "pid Thu Sep 11 16:14:42 2026 command args" for the listening processes */
fn add_detail(processes: &mut HashMap<u32, Process>, listing: &str) {
    for line in listing.lines() {
        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.len() < 7 {
            continue;
        }

        let Ok(pid) = parts[0].parse::<u32>() else {
            continue;
        };

        if let Some(process) = processes.get_mut(&pid) {
            process.start = parts[1..6].join(" ");
            process.args = parts[6..].iter().map(|part| (*part).to_owned()).collect();
        }
    }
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
    fn only_this_users_processes_enter_the_tree_with_their_parent() {
        let tree = parse_tree(
            "  101     1   501\n  102   101   501\n  103     1   0\nbad\n",
            501,
        );

        assert_eq!(tree[&102].parent, 101);
        assert!(tree.contains_key(&101));
        assert!(!tree.contains_key(&103));
    }

    #[test]
    fn listening_processes_gain_their_start_time_and_arguments() {
        let mut tree = parse_tree("101 1 501\n102 101 501\n", 501);

        add_detail(
            &mut tree,
            "  101 Thu Sep 11 16:14:42 2026 /usr/bin/node server.js --port 3000\n  102 Thu Sep  1 09:00:00 2026 vite\n",
        );

        assert_eq!(tree[&101].start, "Thu Sep 11 16:14:42 2026");
        assert_eq!(
            tree[&101].args,
            ["/usr/bin/node", "server.js", "--port", "3000"]
        );
        assert_eq!(tree[&102].start, "Thu Sep 1 09:00:00 2026");
        assert_eq!(tree[&102].args, ["vite"]);
    }

    #[test]
    fn this_processs_own_environment_is_readable() {
        let environment = read_environment(std::process::id()).unwrap();

        assert!(environment.windows(5).any(|window| window == b"PATH="));
    }

    #[tokio::test]
    async fn a_real_scan_finds_a_listener_this_process_owns() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let port = listener.local_addr().unwrap().port();
        let table = read_table().await.unwrap();
        let row = table.sockets.iter().find(|row| row.port == port).unwrap();
        let process = &table.processes[&row.pid];

        assert_eq!(row.pid, std::process::id());
        assert!(!process.start.is_empty());
        assert!(!process.args.is_empty());
    }
}
