use std::future::Future;
use std::sync::Arc;

use markhor_contract::reply::ErrorCode;
use tokio::sync::{OwnedSemaphorePermit, Semaphore, TryAcquireError, watch};

use crate::op_error::OpError;

const MAX_CLONES: u32 = 3;

/* caps clones; shutdown stops and waits for them */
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

        match self.slots.clone().try_acquire_owned() {
            Ok(permit) => Ok(CloneSlot {
                _permit: permit,
                stop,
            }),
            Err(TryAcquireError::Closed) => Err(stopping()),
            Err(TryAcquireError::NoPermits) => Err(OpError::rejected(
                ErrorCode::RateLimited,
                "too many clones are running; try again shortly",
            )),
        }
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
    /* the slot frees only after work's guards ran */
    pub async fn run<T>(
        mut self,
        work: impl Future<Output = Result<T, OpError>>,
    ) -> Result<T, OpError> {
        tokio::select! {
            biased;
            _ = self.stop.wait_for(|stop| *stop) => Err(stopping()),
            done = work => done,
        }
    }
}

#[cfg(test)]
#[path = "project-clone-slots-tests.rs"]
mod tests;
