use std::collections::HashSet;
use std::future::Future;
use std::path::Path;
use std::sync::{Arc, Mutex, MutexGuard};
use std::time::Duration;

use tokio::sync::{Mutex as AsyncMutex, Notify};

use crate::dispatch::folder_run_active::shares_folder;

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
    pub async fn acquire(self: &Arc<Self>, folder: &str, wait: Duration) -> Option<FolderGuard> {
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
                    .any(|path| shares_folder(Path::new(path), Path::new(folder)))
                {
                    held.insert(folder.to_owned());

                    return Some(FolderGuard {
                        locks: self.clone(),
                        folder: folder.to_owned(),
                    });
                }
            }

            if tokio::time::timeout_at(deadline, notified).await.is_err() {
                return None;
            }
        }
    }

    /* runs `claim` only while no action holds the folder */
    pub async fn claim_unless_held<T>(
        &self,
        folder: &str,
        claim: impl Future<Output = T>,
    ) -> Option<T> {
        let _turn = self.gate.lock().await;

        if self
            .lock()
            .iter()
            .any(|path| shares_folder(Path::new(path), Path::new(folder)))
        {
            return None;
        }

        Some(claim.await)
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
mod tests {
    use super::*;

    fn locks() -> Arc<FolderLocks> {
        FolderLocks::new(Arc::new(Notify::new()))
    }

    #[tokio::test]
    async fn a_held_folder_blocks_a_claim_and_a_second_acquire() {
        let locks = locks();
        let guard = locks.acquire("/a", Duration::from_secs(1)).await;

        assert!(guard.is_some());
        assert!(locks.claim_unless_held("/a", async { 1 }).await.is_none());
        assert_eq!(locks.claim_unless_held("/b", async { 1 }).await, Some(1));
        assert!(
            locks
                .acquire("/a", Duration::from_millis(20))
                .await
                .is_none()
        );
    }

    #[tokio::test]
    async fn a_waiter_gets_the_folder_when_the_holder_finishes() {
        let locks = locks();
        let first = locks.acquire("/a", Duration::from_secs(1)).await;
        let waiting = tokio::spawn({
            let locks = locks.clone();

            async move { locks.acquire("/a", Duration::from_secs(5)).await.is_some() }
        });

        tokio::time::sleep(Duration::from_millis(30)).await;
        drop(first);

        assert!(waiting.await.unwrap());
        assert!(locks.claim_unless_held("/a", async { 1 }).await.is_some());
    }

    #[tokio::test]
    async fn releasing_wakes_the_scheduler() {
        let scheduler = Arc::new(Notify::new());
        let locks = FolderLocks::new(scheduler.clone());
        let guard = locks.acquire("/a", Duration::from_secs(1)).await;

        drop(guard);

        tokio::time::timeout(Duration::from_millis(200), scheduler.notified())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn parent_and_child_folders_exclude_actions_and_claims() {
        let locks = locks();
        let guard = locks.acquire("/a/pkg", Duration::from_secs(1)).await;

        assert!(guard.is_some());

        for folder in ["/a", "/a/pkg", "/a/pkg/src"] {
            assert!(locks.claim_unless_held(folder, async { 1 }).await.is_none());
            assert!(
                locks
                    .acquire(folder, Duration::from_millis(10))
                    .await
                    .is_none()
            );
        }

        assert_eq!(
            locks.claim_unless_held("/a/pkg-two", async { 1 }).await,
            Some(1)
        );
    }
}
