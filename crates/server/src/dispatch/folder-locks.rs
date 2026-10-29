use std::collections::HashSet;
use std::future::Future;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::sync::{Mutex as AsyncMutex, Notify};
use zenro_contract::reply::ErrorCode;

use crate::dispatch::folder_identity::folder_identity;
use crate::dispatch::folder_run_active::shares_folder;
use crate::op_error::OpError;
use crate::sync::poison_lock::lock;

/* folders where a git action runs; the queue skips them */
pub struct FolderLocks {
    /* claims and acquires take turns, so a claim never straddles one */
    gate: AsyncMutex<()>,
    held: Mutex<HashSet<String>>,
    freed: Notify,
    scheduler: Arc<Notify>,
}

pub struct FolderGuard {
    locks: Arc<FolderLocks>,
    folder: String,
}

impl FolderGuard {
    pub fn folder(&self) -> &Path {
        Path::new(&self.folder)
    }
}

impl FolderLocks {
    pub fn new(scheduler: Arc<Notify>) -> Arc<Self> {
        Arc::new(Self {
            gate: AsyncMutex::new(()),
            held: Mutex::new(HashSet::new()),
            freed: Notify::new(),
            scheduler,
        })
    }

    /* waits for the holder; None when it outlasts `wait` */
    pub async fn acquire(
        self: &Arc<Self>,
        folder: &str,
        wait: Duration,
    ) -> Result<Option<FolderGuard>, OpError> {
        Ok(self
            .acquire_many(&[folder], wait)
            .await?
            .and_then(|mut guards| guards.pop()))
    }

    /* the caller names the error when the holder outlasts `wait` */
    pub async fn acquire_or(
        self: &Arc<Self>,
        folder: &str,
        wait: Duration,
        busy: impl FnOnce() -> OpError,
    ) -> Result<FolderGuard, OpError> {
        self.acquire(folder, wait).await?.ok_or_else(busy)
    }

    pub async fn acquire_or_busy(
        self: &Arc<Self>,
        folder: &str,
        wait: Duration,
    ) -> Result<FolderGuard, OpError> {
        self.acquire_or(folder, wait, || {
            OpError::rejected(ErrorCode::GitBusy, "another operation holds this folder")
        })
        .await
    }

    /* runs `claim` only while no action holds the folder */
    pub async fn claim_unless_held<T>(
        &self,
        folder: &str,
        claim: impl Future<Output = T>,
    ) -> Result<Option<T>, OpError> {
        let folder = folder_identity(Path::new(folder))?;
        let _turn = self.gate.lock().await;

        if is_held(&self.lock(), &folder) {
            return Ok(None);
        }

        Ok(Some(claim.await))
    }

    pub fn require_available(&self, folders: &[String]) -> Result<(), OpError> {
        for folder in folders {
            let identity = folder_identity(Path::new(folder))?;

            if is_held(&self.lock(), &identity) {
                return Err(OpError::rejected(
                    ErrorCode::GitBusy,
                    "this folder is busy; retry after it finishes",
                ));
            }
        }

        Ok(())
    }

    pub(crate) fn require_no_holders(&self) -> Result<(), OpError> {
        if self.lock().is_empty() {
            return Ok(());
        }

        Err(OpError::rejected(
            ErrorCode::GitBusy,
            "a folder operation is active; retry after it finishes",
        ))
    }

    /* takes its turn with claims; held folders ignored */
    pub async fn in_turn<T>(&self, work: impl Future<Output = T>) -> T {
        let _turn = self.gate.lock().await;

        work.await
    }

    fn lock(&self) -> MutexGuard<'_, HashSet<String>> {
        lock(&self.held)
    }
}

fn is_held(held: &HashSet<String>, folder: &Path) -> bool {
    held.iter()
        .any(|path| shares_folder(Path::new(path), folder))
}

impl Drop for FolderGuard {
    fn drop(&mut self) {
        self.locks.lock().remove(&self.folder);
        self.locks.freed.notify_waiters();
        /* a send queued during the action goes now */
        self.locks.scheduler.notify_one();
    }
}

#[cfg(test)]
#[path = "folder-locks-tests.rs"]
mod tests;

#[path = "folder-locks-acquire.rs"]
mod acquire;
