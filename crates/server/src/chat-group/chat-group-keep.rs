use markhor_contract::chat_group::{
    DiscardedGroupChat, GroupMemberState, KeepGroupChat, KeepGroupReply,
};
use markhor_contract::command::{CommandKind, SubmitCommand};
use markhor_contract::ids::{CommandId, ConversationId, GroupId};
use markhor_contract::write::ArchiveConversation;
use rusqlite::params;

use crate::chat_group::rows::find_group;
use crate::chat_group::view::group_view;
use crate::command::active::active_run;
use crate::command::submit::submit_command;
use crate::command::text::text_command;
use crate::conversation::archive::archive_conversation;
use crate::op_error::OpError;
use crate::server_app::App;

/* a turn that ended meanwhile is fine; any other failure is logged */
async fn stop_turn(app: &App, chat: ConversationId) {
    let found = app.store.read(move |conn| active_run(conn, chat)).await;
    let run = match found {
        Ok(Some(run)) => run,
        Ok(None) => return,
        Err(error) => {
            tracing::warn!(%chat, %error, "could not look up the turn to stop");
            return;
        }
    };
    let body = SubmitCommand {
        expected_run_id: Some(run),
        ..text_command(
            CommandId(uuid::Uuid::now_v7()),
            CommandKind::Interrupt,
            String::new(),
        )
    };

    if let Err(error) = submit_command(&app.submit, chat, body).await {
        tracing::warn!(%chat, %error, "could not stop a discarded chat's turn");
    }
}

/* the others are stopped and archived; no worktree is removed */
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
            let Some(view) = group_view(tx, group)? else {
                return Err(OpError::not_found("group not found"));
            };
            let started = |member: &&markhor_contract::chat_group::GroupMemberView| {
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
        stop_turn(app, chat.conversation_id).await;

        let archive = ArchiveConversation {
            remove_worktree: false,
        };

        archive_conversation(&app.worktrees, chat.conversation_id, archive).await?;
    }

    Ok(KeepGroupReply {
        environment_id: meta.environment_id,
        replayed,
        group_id: group,
        kept,
        archived: discarded,
    })
}
