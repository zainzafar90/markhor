use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;
use tokio::sync::{Mutex as TurnLock, OwnedMutexGuard, watch};

use crate::op_error::OpError;

/* the request a project id binds to */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneKey {
    pub url: String,
    pub path: PathBuf,
}

struct Held {
    key: CloneKey,
    turn: Arc<TurnLock<()>>,
    cancel: Arc<watch::Sender<bool>>,
    users: usize,
}

fn claims() -> MutexGuard<'static, HashMap<ProjectId, Held>> {
    static CLAIMS: OnceLock<Mutex<HashMap<ProjectId, Held>>> = OnceLock::new();

    CLAIMS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/* in flight only; stored clone_url binds finished */
#[derive(Debug)]
pub struct CloneClaim {
    id: ProjectId,
    turn: Option<OwnedMutexGuard<()>>,
    cancel: watch::Receiver<bool>,
}

impl Drop for CloneClaim {
    fn drop(&mut self) {
        let mut held = claims();

        self.turn = None;

        if let Entry::Occupied(mut claim) = held.entry(self.id) {
            claim.get_mut().users -= 1;

            if claim.get().users == 0 {
                claim.remove();
            }
        }
    }
}

fn join(id: ProjectId, key: CloneKey) -> Result<(CloneClaim, Arc<TurnLock<()>>), OpError> {
    let mut held = claims();
    let claim = match held.entry(id) {
        Entry::Occupied(claim) if claim.get().key != key => {
            return Err(OpError::rejected(
                ErrorCode::ProjectIdConflict,
                "project_id was already used with a different body",
            ));
        }
        Entry::Occupied(claim) => claim.into_mut(),
        Entry::Vacant(free) => free.insert(Held {
            key,
            turn: Arc::default(),
            cancel: Arc::new(watch::channel(false).0),
            users: 0,
        }),
    };
    let cancel = claim.cancel.subscribe();

    claim.users += 1;

    Ok((
        CloneClaim {
            id,
            turn: None,
            cancel,
        },
        claim.turn.clone(),
    ))
}

fn cancelled() -> OpError {
    OpError::rejected(
        ErrorCode::CloneCancelled,
        "the clone was cancelled; nothing was kept",
    )
}

async fn raised(flag: &mut watch::Receiver<bool>) {
    if flag.wait_for(|raised| *raised).await.is_err() {
        std::future::pending::<()>().await;
    }
}

/* a retry waits, then replays the finished clone */
pub async fn claim_clone(id: ProjectId, key: CloneKey) -> Result<CloneClaim, OpError> {
    let (mut claim, turn) = join(id, key)?;
    let mut cancel = claim.cancel.clone();

    tokio::select! {
        biased;
        () = raised(&mut cancel) => return Err(cancelled()),
        guard = turn.lock_owned() => claim.turn = Some(guard),
    }

    Ok(claim)
}

impl CloneClaim {
    pub async fn cancelled(&mut self) -> OpError {
        raised(&mut self.cancel).await;

        cancelled()
    }
}

/* idempotent; returns once every request on it left */
pub async fn cancel_clone(id: ProjectId) {
    let Some(cancel) = claims().get(&id).map(|held| held.cancel.clone()) else {
        return;
    };

    cancel.send_replace(true);
    cancel.closed().await;
}

#[cfg(test)]
#[path = "project-clone-claim-tests.rs"]
mod tests;
