use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, PoisonError};

use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;
use tokio::sync::{Mutex as TurnLock, OwnedMutexGuard};

use crate::op_error::OpError;

/* the whole request a project id is bound to */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneKey {
    pub url: String,
    pub path: PathBuf,
}

struct Held {
    key: CloneKey,
    turn: Arc<TurnLock<()>>,
    users: usize,
}

fn claims() -> MutexGuard<'static, HashMap<ProjectId, Held>> {
    static CLAIMS: OnceLock<Mutex<HashMap<ProjectId, Held>>> = OnceLock::new();

    CLAIMS
        .get_or_init(Mutex::default)
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
}

/* in flight only; the stored clone_url binds finished ids */
#[derive(Debug)]
pub struct CloneClaim {
    id: ProjectId,
    turn: Option<OwnedMutexGuard<()>>,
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
            users: 0,
        }),
    };

    claim.users += 1;

    Ok((CloneClaim { id, turn: None }, claim.turn.clone()))
}

/* a retry waits, then replays the finished clone */
pub async fn claim_clone(id: ProjectId, key: CloneKey) -> Result<CloneClaim, OpError> {
    let (mut claim, turn) = join(id, key)?;

    claim.turn = Some(turn.lock_owned().await);

    Ok(claim)
}

#[cfg(test)]
#[path = "project-clone-claim-tests.rs"]
mod tests;
