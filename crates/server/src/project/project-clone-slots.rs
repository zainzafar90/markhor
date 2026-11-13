use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use markhor_contract::ids::ProjectId;
use markhor_contract::reply::ErrorCode;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError, watch};

use crate::op_error::OpError;

const MAX_CLONES: u32 = 3;

type Running = Arc<Mutex<HashMap<ProjectId, Arc<watch::Sender<bool>>>>>;

/* caps clones; shutdown and cancel wait for cleanup */
#[derive(Clone)]
pub struct CloneSlots {
    slots: Arc<Semaphore>,
    stop: Arc<watch::Sender<bool>>,
    running: Running,
}

pub struct CloneSlot {
    _permit: OwnedSemaphorePermit,
    stop: watch::Receiver<bool>,
    cancel: watch::Receiver<bool>,
    id: ProjectId,
    running: Running,
}

impl Default for CloneSlots {
    fn default() -> Self {
        Self {
            slots: Arc::new(Semaphore::new(MAX_CLONES as usize)),
            stop: Arc::new(watch::channel(false).0),
            running: Running::default(),
        }
    }
}

fn stopping() -> OpError {
    OpError::rejected(ErrorCode::RateLimited, "the server is stopping; try again")
}

fn running(map: &Running) -> MutexGuard<'_, HashMap<ProjectId, Arc<watch::Sender<bool>>>> {
    map.lock().unwrap_or_else(PoisonError::into_inner)
}

impl CloneSlots {
    /* rate_limited: the phone retries with the same id */
    pub fn admit(&self, id: ProjectId) -> Result<CloneSlot, OpError> {
        let stop = self.stop.subscribe();

        if *stop.borrow() {
            return Err(stopping());
        }

        let permit = match self.slots.clone().try_acquire_owned() {
            Ok(permit) => permit,
            Err(TryAcquireError::Closed) => return Err(stopping()),
            Err(TryAcquireError::NoPermits) => {
                return Err(OpError::rejected(
                    ErrorCode::RateLimited,
                    "too many clones are running; try again shortly",
                ));
            }
        };
        let (cancel_tx, cancel) = watch::channel(false);

        running(&self.running).insert(id, Arc::new(cancel_tx));

        Ok(CloneSlot {
            _permit: permit,
            stop,
            cancel,
            id,
            running: self.running.clone(),
        })
    }

    /* idempotent; returns once that clone cleaned up */
    pub async fn cancel(&self, id: ProjectId) {
        let Some(cancel) = running(&self.running).get(&id).cloned() else {
            return;
        };

        cancel.send_replace(true);
        cancel.closed().await;
    }

    pub async fn stop(&self) {
        self.stop.send_replace(true);

        if self.slots.acquire_many(MAX_CLONES).await.is_err() {
            return;
        }

        self.slots.close();
    }
}

impl CloneSlot {
    /* the slot frees only when dropped */
    pub async fn stopped(&mut self) -> OpError {
        tokio::select! {
            () = raised(&mut self.stop) => stopping(),
            () = raised(&mut self.cancel) => OpError::rejected(
                ErrorCode::CloneCancelled,
                "the clone was cancelled; nothing was kept",
            ),
        }
    }
}

async fn raised(flag: &mut watch::Receiver<bool>) {
    if flag.wait_for(|raised| *raised).await.is_err() {
        std::future::pending::<()>().await;
    }
}

impl Drop for CloneSlot {
    fn drop(&mut self) {
        running(&self.running).remove(&self.id);
    }
}

#[cfg(test)]
#[path = "project-clone-slots-tests.rs"]
mod tests;
