use std::collections::HashMap;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use crate::op_error::OpError;
use crate::process::record::unfinished_processes;
use crate::process::shared::{forget_shared, shared_groups};
use crate::process::stop::{Leftover, stop_leftover};
use crate::scripts::leftover::stop_script_group;
use crate::scripts::run_row::{forget_group, leftover_groups};
use crate::store::handle::Store;
use crate::terminal::groups::{forget_group as forget_terminal, terminal_groups};
use crate::warm::store::{WarmProcess, forget_warm, warm_processes};

/* TERM-resistant groups each take the grace */
const CLEANUP_PARALLEL: usize = 8;

type Identity = (u32, String);
type Stopped = Result<Leftover, String>;

struct Owned {
    owner: String,
    identity: Identity,
    warm: Option<WarmProcess>,
}

/* boot step 1: before any run is marked */
pub async fn stop_leftover_processes(store: &Store) -> Result<usize, OpError> {
    let running = store.read(|conn| unfinished_processes(conn)).await?;
    let parked = store.read(|conn| warm_processes(conn)).await?;
    let scripts = store.read(|conn| leftover_groups(conn)).await?;
    let shared = store.read(|conn| shared_groups(conn)).await?;
    let terminals = store.read(|conn| terminal_groups(conn)).await?;
    let script_groups: Vec<(u32, String)> = scripts
        .iter()
        .cloned()
        .chain(
            shared
                .iter()
                .map(|(_, group, marker)| (*group, marker.clone())),
        )
        .collect();
    let owned: Vec<Owned> = running
        .into_iter()
        .map(|owned| Owned {
            owner: format!("run {}", owned.run_id),
            identity: (owned.process_group, owned.start_marker),
            warm: None,
        })
        .chain(parked.into_iter().map(|parked| Owned {
            owner: format!("warm chat {}", parked.conversation_id),
            identity: (parked.process_group, parked.start_marker.clone()),
            warm: Some(parked),
        }))
        .chain(scripts.into_iter().map(|(group, marker)| Owned {
            owner: "script run".to_owned(),
            identity: (group, marker),
            warm: None,
        }))
        .chain(terminals.into_iter().map(|(group, marker)| Owned {
            owner: "terminal shell".to_owned(),
            identity: (group, marker),
            warm: None,
        }))
        .chain(shared.into_iter().map(|(harness, group, marker)| Owned {
            owner: format!("shared {harness} server"),
            identity: (group, marker),
            warm: None,
        }))
        .collect();

    if owned.is_empty() {
        return Ok(0);
    }

    let (stopped, confirmed, cleared) = tokio::task::spawn_blocking(move || {
        let outcomes = stop_each_once(&owned, CLEANUP_PARALLEL, |(group, marker)| {
            if script_groups.contains(&(*group, marker.clone())) {
                return stop_script_group(*group, marker);
            }

            stop_leftover(*group, marker)
        });

        settle(&owned, &outcomes)
    })
    .await
    .map_err(|join| OpError::Persistence(format!("leftover cleanup task failed: {join}")))?;

    if !confirmed.is_empty() || !cleared.is_empty() {
        store
            .write(move |tx| {
                confirmed
                    .iter()
                    .try_for_each(|process| forget_warm(tx, process))?;
                cleared.iter().try_for_each(|(group, marker)| {
                    forget_group(tx, *group, marker)?;
                    forget_terminal(tx, *group, marker)?;
                    forget_shared(tx, *group, marker)
                })
            })
            .await?;
    }

    Ok(stopped)
}

/* each identity once, a few at a time */
fn stop_each_once(
    owned: &[Owned],
    parallel: usize,
    stop: impl Fn(&Identity) -> Stopped + Sync,
) -> HashMap<Identity, Stopped> {
    let mut identities: Vec<&Identity> = owned.iter().map(|owned| &owned.identity).collect();

    identities.sort();
    identities.dedup();

    let next = AtomicUsize::new(0);
    let outcomes = Mutex::new(HashMap::new());

    std::thread::scope(|scope| {
        for _ in 0..parallel.clamp(1, identities.len().max(1)) {
            scope.spawn(|| {
                while let Some(identity) = identities.get(next.fetch_add(1, Ordering::SeqCst)) {
                    let stopped = stop(identity);

                    if let Ok(mut outcomes) = outcomes.lock() {
                        outcomes.insert((*identity).clone(), stopped);
                    }
                }
            });
        }
    });

    outcomes
        .into_inner()
        .unwrap_or_else(|poisoned| poisoned.into_inner())
}

/* stopped count, and warm rows safe to forget */
fn settle(
    owned: &[Owned],
    outcomes: &HashMap<Identity, Stopped>,
) -> (usize, Vec<WarmProcess>, Vec<Identity>) {
    let mut confirmed = Vec::new();
    let mut cleared = Vec::new();

    for owned in owned {
        let outcome = outcomes
            .get(&owned.identity)
            .cloned()
            .unwrap_or_else(|| Err("cleanup never ran".to_owned()));

        log_outcome(&owned.owner, owned.identity.0, &outcome);

        let done = matches!(&outcome, Ok(leftover) if *leftover != Leftover::Orphaned);

        if let (true, Some(warm)) = (done, &owned.warm) {
            confirmed.push(warm.clone());
        }

        if done {
            cleared.push(owned.identity.clone());
        }
    }

    let stopped = outcomes
        .values()
        .filter(|outcome| matches!(outcome, Ok(Leftover::Terminated | Leftover::Killed)))
        .count();

    (stopped, confirmed, cleared)
}

fn log_outcome(owner: &str, group: u32, outcome: &Stopped) {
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

#[cfg(test)]
#[path = "process-leftovers-tests.rs"]
mod tests;
