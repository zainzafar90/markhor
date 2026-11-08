use std::path::Path;
use std::time::Duration;

use markhor_contract::reply::ErrorCode;

use crate::dispatch::folder_identity::folder_identity;
use crate::dispatch::folder_locks::FolderGuard;
use crate::dispatch::folder_run_active::shares_folder;
use crate::op_error::OpError;
use crate::sync::poison_lock::lock;
use crate::warm::chats::WarmChats;

const RELEASE_WAIT: Duration = Duration::from_secs(15);

impl WarmChats {
    /* held through teardown; idle agents can wake autonomously */
    pub async fn quiesce_folder(&self, guard: &FolderGuard) -> Result<(), OpError> {
        self.quiesce_within(guard, RELEASE_WAIT).await
    }

    async fn quiesce_within(&self, guard: &FolderGuard, wait: Duration) -> Result<(), OpError> {
        let parked: Vec<_> = lock(&self.entries)
            .iter()
            .map(|(id, entry)| (*id, entry.clone()))
            .collect();

        for (id, entry) in parked {
            let folder = folder_identity(Path::new(entry.fingerprint.cwd()))?;

            if !shares_folder(guard.folder(), &folder) {
                continue;
            }

            let adapter = self
                .adapters
                .get(entry.fingerprint.harness())
                .ok_or_else(|| {
                    OpError::rejected(ErrorCode::GitFailed, "native owner has no adapter")
                })?;

            let activity = adapter.warm_activity(id).ok_or_else(|| {
                OpError::rejected(
                    ErrorCode::RunActive,
                    "native background work cannot be checked in this folder",
                )
            })?;

            if activity.busy {
                return Err(OpError::rejected(
                    ErrorCode::RunActive,
                    "native background work is active in this folder",
                ));
            }

            tokio::time::timeout(wait, self.release(id, Some(entry.generation)))
                .await
                .map_err(|_| {
                    OpError::rejected(ErrorCode::GitTimeout, "a native owner did not stop in time")
                })?;
        }

        Ok(())
    }
}

#[cfg(test)]
#[path = "warm-folder-admission-tests.rs"]
mod tests;
