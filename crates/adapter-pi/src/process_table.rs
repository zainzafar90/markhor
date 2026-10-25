use std::io;

/* start time tells a reused pid apart */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessRow {
    pub pid: i32,
    pub ppid: i32,
    pub pgid: i32,
    pub start: String,
}

#[cfg(target_os = "linux")]
pub fn read_process_table() -> io::Result<Vec<ProcessRow>> {
    let mut rows = Vec::new();

    for entry in std::fs::read_dir("/proc")? {
        let Some(pid) = entry?.file_name().to_str().and_then(|n| n.parse().ok()) else {
            continue;
        };

        /* gone between listing and reading */
        let Ok(stat) = std::fs::read_to_string(format!("/proc/{pid}/stat")) else {
            continue;
        };

        rows.extend(stat_row(pid, &stat));
    }

    Ok(rows)
}

#[cfg(not(target_os = "linux"))]
pub fn read_process_table() -> io::Result<Vec<ProcessRow>> {
    let output = std::process::Command::new("ps")
        .args(["-A", "-o", "pid=,ppid=,pgid=,lstart="])
        .env("LC_ALL", "C")
        .output()?;

    if !output.status.success() {
        return Err(io::Error::other(format!("ps failed: {}", output.status)));
    }

    Ok(String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter_map(ps_row)
        .collect())
}

/* fields after the name; it may hold spaces */
#[cfg(any(target_os = "linux", test))]
fn stat_row(pid: i32, stat: &str) -> Option<ProcessRow> {
    let fields: Vec<&str> = stat[stat.rfind(')')? + 1..].split_whitespace().collect();

    Some(ProcessRow {
        pid,
        ppid: fields.get(1)?.parse().ok()?,
        pgid: fields.get(2)?.parse().ok()?,
        start: (*fields.get(19)?).to_owned(),
    })
}

#[cfg(any(not(target_os = "linux"), test))]
fn ps_row(line: &str) -> Option<ProcessRow> {
    let mut fields = line.split_whitespace();
    let mut number = || fields.next()?.parse().ok();
    let (pid, ppid, pgid) = (number()?, number()?, number()?);
    let start = fields.collect::<Vec<_>>().join(" ");

    (!start.is_empty()).then_some(ProcessRow {
        pid,
        ppid,
        pgid,
        start,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rows_parse_from_proc_stat_and_ps() {
        let stat = "42 (my odd) name) S 7 40 40 0 -1 4194560 1 0 0 0 1 2 0 0 20 0 1 0 98765 1000";
        let line = "   42     7    40 Thu Oct 22 22:38:13 2026   ";
        let row = |start: &str| ProcessRow {
            pid: 42,
            ppid: 7,
            pgid: 40,
            start: start.to_owned(),
        };

        assert_eq!(stat_row(42, stat), Some(row("98765")));
        assert_eq!(ps_row(line), Some(row("Thu Oct 22 22:38:13 2026")));
        assert_eq!(stat_row(42, "42 (short) S 7"), None);
        assert_eq!(ps_row("42 7"), None);
    }

    #[test]
    fn the_live_table_holds_this_process() {
        let table = read_process_table().unwrap();
        let me = i32::try_from(std::process::id()).unwrap();

        assert!(
            table
                .iter()
                .any(|row| row.pid == me && !row.start.is_empty())
        );
    }
}
