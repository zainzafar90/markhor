use crate::process::stop::{Leftover, group_alive, stop_leftover};

/* groups that must be wholly gone before their row is forgotten */
pub fn groups_to_confirm(
    scripts: &[(u32, String)],
    shared: &[(String, u32, String)],
) -> Vec<(u32, String)> {
    let shared = shared
        .iter()
        .map(|(_, group, marker)| (*group, marker.clone()));

    scripts.iter().cloned().chain(shared).collect()
}

/* longer than a watchdog's own grace before it kills the group */
const MEMBERS_GRACE: std::time::Duration = std::time::Duration::from_secs(6);

pub fn stop_script_group(group: u32, marker: &str) -> Result<Leftover, String> {
    let outcome = stop_leftover(group, marker)?;

    /* a KILL is sent, not yet seen: both ends are confirmed */
    if !matches!(outcome, Leftover::Terminated | Leftover::Killed) {
        return Ok(outcome);
    }

    let pgid = libc::pid_t::try_from(group).map_err(|error| error.to_string())?;
    let deadline = std::time::Instant::now() + MEMBERS_GRACE;

    /* a watchdog may still be ending the members */
    while group_alive(pgid)? {
        if std::time::Instant::now() >= deadline {
            return Ok(Leftover::Orphaned);
        }

        std::thread::sleep(std::time::Duration::from_millis(100));
    }

    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invalid_script_groups_never_reach_process_signalling() {
        assert!(stop_script_group(0, "marker").is_err());
        assert!(stop_script_group(1, "marker").is_err());
    }
}
