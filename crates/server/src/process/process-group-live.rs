use std::io;

fn running_in_group(stat: &str, group: libc::pid_t) -> Result<bool, String> {
    let (_, fields) = stat
        .rsplit_once(')')
        .ok_or_else(|| "process stat has no name".to_owned())?;
    let mut fields = fields.split_whitespace();
    let state = fields.next();
    let group_field = fields
        .nth(1)
        .and_then(|value| value.parse::<libc::pid_t>().ok());

    match (state, group_field) {
        (Some(state), Some(found)) => Ok(found == group && !matches!(state, "Z" | "X")),
        _ => Err("process stat has no state or group".to_owned()),
    }
}

/* linux retains zombie groups until their parent reaps */
pub(super) fn group_alive(group: libc::pid_t) -> Result<bool, String> {
    let processes =
        std::fs::read_dir("/proc").map_err(|error| format!("cannot list processes: {error}"))?;

    for entry in processes {
        let entry = entry.map_err(|error| format!("cannot list process: {error}"))?;

        if entry.file_name().to_string_lossy().parse::<u32>().is_err() {
            continue;
        }

        match std::fs::read_to_string(entry.path().join("stat")) {
            Ok(stat) if running_in_group(&stat, group)? => return Ok(true),
            Ok(_) => {}
            Err(error) if matches!(error.kind(), io::ErrorKind::NotFound) => {}
            Err(error) if error.raw_os_error() == Some(libc::ESRCH) => {}
            Err(error) => return Err(format!("cannot read process stat: {error}")),
        }
    }

    Ok(false)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_running_members_keep_a_group_alive() {
        for state in ["R", "S", "D", "T"] {
            assert_eq!(
                running_in_group(&format!("5 (job ) name) {state} 1 7"), 7),
                Ok(true)
            );
        }

        for state in ["Z", "X"] {
            assert_eq!(
                running_in_group(&format!("5 (job) {state} 1 7"), 7),
                Ok(false)
            );
        }

        assert_eq!(running_in_group("5 (job) S 1 8", 7), Ok(false));
        assert!(running_in_group("5 (job) S 1", 7).is_err());
    }
}
