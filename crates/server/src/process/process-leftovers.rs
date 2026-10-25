use crate::op_error::OpError;
use crate::process::record::{OwnedProcess, unfinished_processes};
use crate::process::stop::{Leftover, stop_leftover};
use crate::store::handle::Store;

/* boot step 1: before any run is marked */
pub async fn stop_leftover_processes(store: &Store) -> Result<usize, OpError> {
    let owned = store.read(|conn| unfinished_processes(conn)).await?;

    if owned.is_empty() {
        return Ok(0);
    }

    tokio::task::spawn_blocking(move || owned.iter().filter(|owned| stop_one(owned)).count())
        .await
        .map_err(|join| OpError::Persistence(format!("leftover cleanup task failed: {join}")))
}

fn stop_one(owned: &OwnedProcess) -> bool {
    let run_id = owned.run_id;
    let group = owned.process_group;

    match stop_leftover(group, &owned.start_marker) {
        Ok(Leftover::Gone) => {
            tracing::info!(%run_id, group, "leftover agent group already gone");

            false
        }
        Ok(Leftover::Reused) => {
            tracing::warn!(%run_id, group, "pid now belongs to another process; left alone");

            false
        }
        Ok(Leftover::Terminated) => {
            tracing::warn!(%run_id, group, "leftover agent leader ended after SIGTERM");

            true
        }
        Ok(Leftover::Killed) => {
            tracing::warn!(%run_id, group, "killed leftover agent group with SIGKILL");

            true
        }
        Err(error) => {
            tracing::error!(%run_id, group, %error, "could not stop leftover agent group");

            false
        }
    }
}
