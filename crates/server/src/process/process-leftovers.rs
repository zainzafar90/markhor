use crate::op_error::OpError;
use crate::process::record::unfinished_processes;
use crate::process::stop::{Leftover, stop_leftover};
use crate::scripts::run_row::leftover_groups;
use crate::store::handle::Store;
use crate::warm::store::{forget_all_warm, warm_processes};

struct Owned {
    owner: String,
    group: u32,
    marker: String,
}

/* boot step 1: before any run is marked */
pub async fn stop_leftover_processes(store: &Store) -> Result<usize, OpError> {
    let running = store.read(|conn| unfinished_processes(conn)).await?;
    let parked = store.read(|conn| warm_processes(conn)).await?;
    let scripts = store.read(|conn| leftover_groups(conn)).await?;
    let had_parked = !parked.is_empty();
    let owned: Vec<Owned> = running
        .into_iter()
        .map(|owned| Owned {
            owner: format!("run {}", owned.run_id),
            group: owned.process_group,
            marker: owned.start_marker,
        })
        .chain(parked.into_iter().map(|parked| Owned {
            owner: format!("warm chat {}", parked.conversation_id),
            group: parked.process_group,
            marker: parked.start_marker,
        }))
        .chain(scripts.into_iter().map(|(group, marker)| Owned {
            owner: "script run".to_owned(),
            group,
            marker,
        }))
        .collect();

    if owned.is_empty() {
        return Ok(0);
    }

    let stopped =
        tokio::task::spawn_blocking(move || owned.iter().filter(|owned| stop_one(owned)).count())
            .await
            .map_err(|join| {
                OpError::Persistence(format!("leftover cleanup task failed: {join}"))
            })?;

    if had_parked {
        store.write(|tx| forget_all_warm(tx)).await?;
    }

    Ok(stopped)
}

fn stop_one(owned: &Owned) -> bool {
    let owner = &owned.owner;
    let group = owned.group;

    match stop_leftover(group, &owned.marker) {
        Ok(Leftover::Gone) => {
            tracing::info!(owner, group, "leftover agent group already gone");

            false
        }
        Ok(Leftover::Reused) => {
            tracing::warn!(
                owner,
                group,
                "pid now belongs to another process; left alone"
            );

            false
        }
        Ok(Leftover::Terminated) => {
            tracing::warn!(owner, group, "leftover agent leader ended after SIGTERM");

            true
        }
        Ok(Leftover::Killed) => {
            tracing::warn!(owner, group, "killed leftover agent group with SIGKILL");

            true
        }
        Err(error) => {
            tracing::error!(owner, group, %error, "could not stop leftover agent group");

            false
        }
    }
}
