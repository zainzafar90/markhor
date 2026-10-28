use rusqlite::Connection;
use zenro_contract::event::Event;
use zenro_contract::ids::{ConversationId, WorktreeId};
use zenro_contract::worktree::{Worktree, WorktreeFacts, WorktreeKind, WorktreeState};

use crate::conversation::create::chat_event;
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;
use crate::worktree::row::{change_state, insert_worktree};

/* the old row ends and a new one starts, so a rebuild replays both; never commits */
pub fn replace_worktree(
    tx: &Connection,
    meta: EnvironmentMeta,
    old: &Worktree,
    owner: ConversationId,
    branch: &str,
) -> Result<WorktreeFacts, OpError> {
    let facts = WorktreeFacts {
        worktree_id: WorktreeId::new_v7(),
        project_id: old.project_id,
        kind: WorktreeKind::Folder,
        path: old.path.clone(),
        branch: branch.to_owned(),
        base_branch: old.base_branch.clone(),
        base_commit: old.base_commit.clone(),
    };
    let at = now(tx)?;

    change_state(tx, meta, old, WorktreeState::Removed)?;
    insert_worktree(tx, owner, &facts, &at)?;
    append(
        tx,
        meta,
        &at,
        chat_event(owner, Event::WorktreeCreated(facts.clone())),
    )?;

    Ok(facts)
}
