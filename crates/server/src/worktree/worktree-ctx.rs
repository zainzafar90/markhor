use std::sync::Arc;

use markhor_adapter_fake::Barriers;

use crate::dispatch::folder_locks::FolderLocks;
use crate::store::handle::Store;
use crate::terminal::registry::Terminals;
use crate::worktree::size::SizeCache;
use crate::worktree::status_cache::StatusCache;

/* what list, cleanup and removal share */
#[derive(Clone)]
pub struct WorktreeCtx {
    pub store: Store,
    pub barriers: Arc<Barriers>,
    pub folders: Arc<FolderLocks>,
    pub terminals: Terminals,
    pub sizes: SizeCache,
    pub statuses: StatusCache,
}
