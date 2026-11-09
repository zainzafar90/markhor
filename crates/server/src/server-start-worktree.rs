use std::sync::Arc;

use crate::dispatch::folder_locks::FolderLocks;
use crate::store::handle::Store;
use crate::terminal::registry::Terminals;
use crate::worktree::ctx::WorktreeCtx;
use markhor_adapter_fake::Barriers;

pub fn worktree_ctx(
    store: &Store,
    barriers: &Arc<Barriers>,
    folders: &Arc<FolderLocks>,
    terminals: &Terminals,
) -> WorktreeCtx {
    WorktreeCtx {
        store: store.clone(),
        barriers: barriers.clone(),
        folders: folders.clone(),
        terminals: terminals.clone(),
        sizes: Default::default(),
        statuses: Default::default(),
    }
}
