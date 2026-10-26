use std::sync::Arc;

use futures::StreamExt;
use zenro_adapter_fake::Barriers;
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::{RemoveOutcome, Worktree, WorktreeRemoval, WorktreeState};

use crate::dispatch::folder_locks::FolderLocks;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::remove::{Rules, remove_worktree};
use crate::worktree::row::change_state;
use crate::worktree::status::{GIT_PARALLEL, is_merged};

/* open chats keep their folder; only marked merged */
pub async fn clean_merged(
    store: &Store,
    barriers: &Arc<Barriers>,
    folders: &Arc<FolderLocks>,
    records: Vec<Worktree>,
) {
    let checked: Vec<(Worktree, bool)> = futures::stream::iter(records)
        .map(|record| async move {
            let merged = is_merged(&record).await;

            (record, merged)
        })
        .buffered(GIT_PARALLEL)
        .collect()
        .await;

    for (record, merged) in checked {
        if !merged {
            continue;
        }

        if record.state == WorktreeState::Active {
            mark_merged(store, record).await;

            continue;
        }

        let removal = remove_worktree(
            store,
            barriers,
            folders,
            record.worktree_id,
            Rules::Automatic,
        )
        .await;

        match cleanup_of(removal) {
            Cleanup::Removed => {
                tracing::info!(worktree_id = %record.worktree_id, "merged worktree cleaned up");
            }
            Cleanup::Kept => {}
            Cleanup::Busy => {
                tracing::debug!(worktree_id = %record.worktree_id, "merged worktree busy; next list retries");
            }
            Cleanup::Failed(error) => {
                tracing::warn!(worktree_id = %record.worktree_id, %error, "merged worktree cleanup failed");
            }
        }
    }
}

#[derive(Debug)]
enum Cleanup {
    Removed,
    Kept,
    Busy,
    Failed(OpError),
}

/* a held or shared folder is routine */
fn cleanup_of(removal: Result<WorktreeRemoval, OpError>) -> Cleanup {
    match removal {
        Ok(done) if done.outcome == RemoveOutcome::Removed => Cleanup::Removed,
        Ok(_) => Cleanup::Kept,
        Err(error) if error.code() == ErrorCode::GitBusy => Cleanup::Busy,
        Err(error) => Cleanup::Failed(error),
    }
}

async fn mark_merged(store: &Store, record: Worktree) {
    let meta = store.meta();
    let worktree_id = record.worktree_id;
    let marked = store
        .write(move |tx| change_state(tx, meta, &record, WorktreeState::Merged))
        .await;

    if let Err(error) = marked {
        tracing::warn!(%worktree_id, %error, "could not mark the worktree merged");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_busy_or_shared_folder_skips_cleanup_without_a_warning() {
        let busy = OpError::rejected(ErrorCode::GitBusy, "another open chat shares this worktree");

        assert!(matches!(cleanup_of(Err(busy)), Cleanup::Busy));
        assert!(matches!(
            cleanup_of(Err(OpError::Persistence("disk".to_owned()))),
            Cleanup::Failed(_)
        ));
    }
}
