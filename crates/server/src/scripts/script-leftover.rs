use crate::process::stop::{Leftover, signal_group, stop_leftover};

pub fn stop_script_group(group: u32, marker: &str) -> Result<Leftover, String> {
    let outcome = stop_leftover(group, marker)?;

    if outcome != Leftover::Terminated {
        return Ok(outcome);
    }

    let pgid = libc::pid_t::try_from(group).map_err(|error| error.to_string())?;

    if signal_group(pgid, 0)? {
        return Ok(Leftover::Orphaned);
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
