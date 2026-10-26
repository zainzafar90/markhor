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
        let folder = folder_identity(Path::new(folder))?
            .to_string_lossy()
            .into_owned();
        let deadline = tokio::time::Instant::now() + wait;

        loop {
            let notified = self.freed.notified();

            tokio::pin!(notified);
            notified.as_mut().enable();

            {
                let _turn = self.gate.lock().await;

                let mut held = self.lock();

                if !held
                    .iter()
                    .any(|path| shares_folder(Path::new(path), Path::new(&folder)))
                {
                    held.insert(folder.to_owned());

                    return Ok(Some(FolderGuard {
                        locks: self.clone(),
                        folder: folder.to_owned(),
                    }));
                }
            }

            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                return Ok(None);
            }
        }
    }

    pub async fn acquire_or_busy(
        self: &Arc<Self>,
        folder: &str,
        wait: Duration,
    ) -> Result<FolderGuard, OpError> {
        self.acquire(folder, wait).await?.ok_or_else(|| {
            OpError::rejected(ErrorCode::GitBusy, "another operation holds this folder")
        })
    }

    /* runs `claim` only while no action holds the folder */
    pub async fn claim_unless_held<T>(
        &self,
        folder: &str,
        claim: impl Future<Output = T>,
    ) -> Result<Option<T>, OpError> {
        let folder = folder_identity(Path::new(folder))?;
        let _turn = self.gate.lock().await;

        if self
            .lock()
            .iter()
            .any(|path| shares_folder(Path::new(path), &folder))
        {
            return Ok(None);
        }

        Ok(Some(claim.await))
    }

    /* takes its turn with claims; held folders ignored */
    pub async fn in_turn<T>(&self, work: impl Future<Output = T>) -> T {
        let _turn = self.gate.lock().await;

        work.await
    }

    fn lock(&self) -> MutexGuard<'_, HashSet<String>> {
        match self.held.lock() {
            Ok(held) => held,
            Err(poisoned) => poisoned.into_inner(),
        }
    }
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
