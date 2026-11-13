use std::sync::Arc;

use markhor_contract::reply::ErrorCode;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError, watch};

use crate::op_error::OpError;

const MAX_CLONES: u32 = 3;

/* caps clones; shutdown waits for cleanup */
#[derive(Clone)]
pub struct CloneSlots {
    slots: Arc<Semaphore>,
    stop: Arc<watch::Sender<bool>>,
}

pub struct CloneSlot {
    _permit: OwnedSemaphorePermit,
    stop: watch::Receiver<bool>,
}

impl Default for CloneSlots {
    fn default() -> Self {
        Self {
            slots: Arc::new(Semaphore::new(MAX_CLONES as usize)),
            stop: Arc::new(watch::channel(false).0),
        }
    }
}

fn stopping() -> OpError {
    OpError::rejected(ErrorCode::RateLimited, "the server is stopping; try again")
}

impl CloneSlots {
    /* rate_limited: the phone retries with the same id */
    pub fn admit(&self) -> Result<CloneSlot, OpError> {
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

        Ok(CloneSlot {
            _permit: permit,
            stop,
        })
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
        if self.stop.wait_for(|raised| *raised).await.is_err() {
            std::future::pending::<()>().await;
        }

        stopping()
    }
}

#[cfg(test)]
#[path = "project-clone-slots-tests.rs"]
mod tests;
