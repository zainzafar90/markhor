use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, OnceLock, PoisonError};

use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;
use tokio::sync::{Mutex as TurnLock, OwnedMutexGuard};

use crate::op_error::OpError;

const KEEP_IDLE_CLAIMS: usize = 1024;

/* the whole request a project id is bound to */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CloneKey {
    pub url: String,
    pub path: PathBuf,
}

type Claims = Mutex<HashMap<ProjectId, (CloneKey, Arc<TurnLock<()>>)>>;

fn claims() -> &'static Claims {
    static CLAIMS: OnceLock<Claims> = OnceLock::new();

    CLAIMS.get_or_init(Claims::default)
}

/* ponytail: in memory, lost on restart; persist the url to keep it */
fn join(id: ProjectId, key: CloneKey) -> Result<Arc<TurnLock<()>>, OpError> {
    let mut held = claims().lock().unwrap_or_else(PoisonError::into_inner);

    if held.len() > KEEP_IDLE_CLAIMS {
        held.retain(|_, (_, lock)| Arc::strong_count(lock) > 1);
    }

    match held.entry(id) {
        Entry::Occupied(claim) if claim.get().0 != key => Err(OpError::rejected(
            ErrorCode::ProjectIdConflict,
            "project_id was already used with a different body",
        )),
        Entry::Occupied(claim) => Ok(claim.get().1.clone()),
        Entry::Vacant(free) => Ok(free.insert((key, Arc::default())).1.clone()),
    }
}

/* a retry waits, then replays the finished clone */
pub async fn claim_clone(id: ProjectId, key: CloneKey) -> Result<OwnedMutexGuard<()>, OpError> {
    Ok(join(id, key)?.lock_owned().await)
}

#[cfg(test)]
#[path = "project-clone-claim-tests.rs"]
mod tests;
