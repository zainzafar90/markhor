use std::sync::Arc;
use std::time::Duration;

use tokio::sync::{OwnedSemaphorePermit, Semaphore};

/* decision 38: one budget across every concurrent upload */
pub const UPLOAD_BUDGET_BYTES: u32 = 512 * 1024 * 1024;
const UPLOAD_WAIT: Duration = Duration::from_secs(2);

/* shared by every request; clones draw on the same bytes */
#[derive(Clone)]
pub struct UploadBudget {
    bytes: Arc<Semaphore>,
    total: u32,
    wait: Duration,
}

/* the bytes return when the last clone drops, i.e. when the chunk is gone */
#[derive(Clone)]
pub struct Reserved {
    _permit: Arc<OwnedSemaphorePermit>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct BudgetFull;

impl UploadBudget {
    pub fn new() -> Self {
        Self::with_limits(UPLOAD_BUDGET_BYTES, UPLOAD_WAIT)
    }

    pub fn with_limits(total: u32, wait: Duration) -> Self {
        Self {
            bytes: Arc::new(Semaphore::new(total as usize)),
            total,
            wait,
        }
    }

    /* waits briefly for room, then refuses; never blocks for long */
    pub async fn reserve(&self, bytes: u32) -> Result<Reserved, BudgetFull> {
        let wanted = bytes.min(self.total);
        let acquired =
            tokio::time::timeout(self.wait, self.bytes.clone().acquire_many_owned(wanted)).await;

        match acquired {
            Ok(Ok(permit)) => Ok(Reserved {
                _permit: Arc::new(permit),
            }),
            Ok(Err(_)) | Err(_) => Err(BudgetFull),
        }
    }
}

impl Default for UploadBudget {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "attachment-budget-tests.rs"]
mod tests;
