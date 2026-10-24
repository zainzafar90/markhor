use std::sync::Arc;

use zenro_adapter_fake::Barriers;
use zenro_contract::worktree::{RemoveOutcome, Worktree, WorktreeState};

use crate::store::handle::Store;
use crate::worktree::remove::{Rules, remove_worktree};
use crate::worktree::row::change_state;
use crate::worktree::status::is_merged;

/* merged and safe: removed; merged but kept: marked */
pub async fn clean_merged(store: &Store, barriers: &Arc<Barriers>, records: Vec<Worktree>) {
    for record in records {
        if !is_merged(&record).await {
            continue;
        }

        let removal = remove_worktree(store, barriers, record.worktree_id, Rules::Automatic).await;

        match removal {
            Ok(done) if done.outcome == RemoveOutcome::Removed => {
                tracing::info!(worktree_id = %record.worktree_id, "merged worktree cleaned up");
            }
            Ok(_) if record.state == WorktreeState::Active => mark_merged(store, record).await,
            Ok(_) => {}
            Err(error) => {
                tracing::warn!(worktree_id = %record.worktree_id, %error, "merged worktree cleanup failed");
            }
        }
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
