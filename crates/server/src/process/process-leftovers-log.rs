use crate::process::stop::Leftover;

pub(super) fn log_outcome(owner: &str, group: u32, outcome: &Result<Leftover, String>) {
    match outcome {
        Ok(Leftover::Gone) => tracing::info!(owner, group, "leftover agent group already gone"),
        Ok(Leftover::Reused) => {
            tracing::warn!(
                owner,
                group,
                "pid now belongs to another process; left alone"
            )
        }
        Ok(Leftover::Terminated) => {
            tracing::warn!(owner, group, "leftover agent leader ended after SIGTERM")
        }
        Ok(Leftover::Killed) => {
            tracing::warn!(owner, group, "killed leftover agent group with SIGKILL")
        }
        Ok(Leftover::Orphaned) => {
            tracing::warn!(
                owner,
                group,
                "leader gone, group members live; left, row kept"
            )
        }
        Err(error) => {
            tracing::error!(owner, group, %error, "could not stop leftover agent group; row kept")
        }
    }
}
