use markhor_contract::ids::ConversationId;
use markhor_contract::worktree::WorktreeState;
use markhor_contract::write::ArchiveReply;

use crate::conversation::archive::{archive_reply, archived_at, set_archived};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::transfer::moves::refuse_if_leaving;
use crate::worktree::row::{change_state, live_worktree_of};

pub async fn unarchive_conversation(
    store: &Store,
    folders: &crate::dispatch::folder_locks::FolderLocks,
    conversation_id: ConversationId,
) -> Result<ArchiveReply, OpError> {
    let meta = store.meta();

    folders
        .admit_chat(
            store,
            conversation_id,
            None,
            store.write(move |tx| {
                refuse_if_leaving(tx, conversation_id)?;

                if archived_at(tx, conversation_id)?.is_none() {
                    return Ok(archive_reply(
                        meta.environment_id,
                        conversation_id,
                        true,
                        false,
                    ));
                }

                set_archived(tx, meta, conversation_id, false)?;

                if let Some(worktree) = live_worktree_of(tx, conversation_id)?
                    && worktree.state == WorktreeState::Abandoned
                {
                    change_state(tx, meta, &worktree, WorktreeState::Active)?;
                }

                Ok(archive_reply(
                    meta.environment_id,
                    conversation_id,
                    false,
                    false,
                ))
            }),
        )
        .await?
}
