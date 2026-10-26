use rusqlite::params;
use zenro_contract::chat_group::{
    DiscardedGroupChat, GroupMemberState, KeepGroupChat, KeepGroupReply,
};
use zenro_contract::ids::GroupId;
use zenro_contract::write::ArchiveConversation;

use crate::conversation::archive::archive_conversation;
use crate::fan_out::rows::find_group;
use crate::fan_out::view::group_view;
use crate::op_error::OpError;
use crate::server_app::App;

/* the others are archived; no worktree is removed */
pub async fn keep_group_chat(
    app: &App,
    group: GroupId,
    body: KeepGroupChat,
) -> Result<KeepGroupReply, OpError> {
    let meta = app.store.meta();
    let kept = body.conversation_id;
    let (replayed, discarded) = app
        .store
        .write(move |tx| {
            let Some(stored) = find_group(tx, group)? else {
                return Err(OpError::not_found("group not found"));
            };
            let Some(view) = group_view(tx, group, false)? else {
                return Err(OpError::not_found("group not found"));
            };
            let started = |member: &&zenro_contract::chat_group::GroupMemberView| {
                member.state == GroupMemberState::Started
            };

            if !view
                .members
                .iter()
                .filter(started)
                .any(|member| member.conversation_id == kept)
            {
                return Err(OpError::invalid("that chat is not a started member"));
            }

            match stored.kept {
                Some(earlier) if earlier != kept => {
                    return Err(OpError::invalid("another chat was already kept"));
                }
                Some(_) => {}
                None => {
                    tx.execute(
                        "UPDATE chat_groups SET kept_conversation_id = ?2 WHERE group_id = ?1",
                        params![group.to_string(), kept.to_string()],
                    )?;
                }
            }

            let discarded: Vec<DiscardedGroupChat> = view
                .members
                .iter()
                .filter(started)
                .filter(|member| member.conversation_id != kept)
                .map(|member| DiscardedGroupChat {
                    conversation_id: member.conversation_id,
                    worktree_id: member.worktree_id,
                })
                .collect();

            Ok((stored.kept.is_some(), discarded))
        })
        .await?;

    for chat in &discarded {
        let archive = ArchiveConversation {
            remove_worktree: false,
        };

        archive_conversation(
            &app.store,
            &app.barriers,
            &app.folder_locks,
            chat.conversation_id,
            archive,
        )
        .await?;
    }

    Ok(KeepGroupReply {
        environment_id: meta.environment_id,
        replayed,
        group_id: group,
        kept,
        archived: discarded,
    })
}
