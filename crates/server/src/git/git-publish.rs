use std::path::PathBuf;

use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::git::{PublishBody, PublishReply};
use zenro_contract::ids::{ConversationId, ProjectId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::Worktree;

use crate::command::receipt::parse_uuid;
use crate::git::publish_record::{branch_record, record_published};
use crate::git::publish_steps::{
    ahead_of, check_out, commit_all, create_github_repo, existing_pr, open_pr, push, require_gh,
};
use crate::git::repo::{commit_of, has_remote, origin_url, require_repo};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::row::live_worktree_of;

const MAX_MESSAGE_CHARS: usize = 10_000;

struct Chat {
    title: String,
    project: PathBuf,
    project_id: ProjectId,
    running: bool,
    worktree: Option<Worktree>,
}

/* each step skips itself when already done */
pub async fn publish_chat(
    store: &Store,
    conversation_id: ConversationId,
    body: PublishBody,
) -> Result<PublishReply, OpError> {
    let message = checked_message(body.message)?;
    let chat = store
        .read(move |conn| load_chat(conn, conversation_id))
        .await?;

    if chat.running {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "wait for the run to finish",
        ));
    }

    require_repo(&chat.project).await?;

    let worktree = match chat.worktree {
        Some(worktree) => worktree,
        None => branch_record(store, conversation_id, chat.project_id, &chat.project).await?,
    };
    let dir = PathBuf::from(&worktree.path);

    require_repo(&dir).await?;
    check_out(&dir, &worktree.branch).await?;

    let committed = commit_all(&dir, message.as_deref(), &chat.title).await?;

    if ahead_of(&dir, &worktree.base_branch, &worktree.branch).await? == 0 {
        return Err(OpError::rejected(
            ErrorCode::NoChanges,
            "nothing to publish",
        ));
    }

    let published_repo_url = if has_remote(&chat.project).await? {
        None
    } else {
        Some(create_github_repo(&chat.project).await?)
    };
    let pushed = push(&dir, &worktree.branch).await?;
    let pr = match origin_url(&dir).await? {
        Some(url) if url.contains("github.com") => {
            require_gh(&dir).await?;

            let found = existing_pr(&dir, &worktree.branch).await?;
            let body = message.unwrap_or_default();

            Some(match found {
                Some(pr) => pr,
                None => {
                    open_pr(
                        &dir,
                        &worktree.branch,
                        &worktree.base_branch,
                        &chat.title,
                        &body,
                    )
                    .await?
                }
            })
        }
        _ => None,
    };
    let commit = commit_of(&dir, &worktree.branch).await?;
    let pr_url = pr.as_ref().map(|pr| pr.url.clone());
    let pr_number = pr.as_ref().map(|pr| pr.number);
    let changed = committed
        || pushed
        || published_repo_url.is_some()
        || pr_url != worktree.pr_url
        || pr_number != worktree.pr_number;

    if changed {
        record_published(store, &worktree, commit.clone(), pr_url.clone(), pr_number).await?;
    }

    Ok(PublishReply {
        environment_id: store.meta().environment_id,
        conversation_id,
        worktree_id: worktree.worktree_id,
        branch: worktree.branch,
        commit,
        pr_url,
        pr_number,
        published_repo_url,
    })
}

fn checked_message(message: Option<String>) -> Result<Option<String>, OpError> {
    let Some(message) = message else {
        return Ok(None);
    };
    let message = message.trim();

    if message.is_empty() || message.chars().count() > MAX_MESSAGE_CHARS {
        return Err(OpError::invalid("message must be 1 to 10000 characters"));
    }

    Ok(Some(message.to_owned()))
}

fn load_chat(conn: &Connection, id: ConversationId) -> Result<Chat, OpError> {
    let row: Option<(String, Option<String>, Option<String>, bool)> = conn
        .query_row(
            "SELECT c.title, c.project_id, p.path,
                 EXISTS (SELECT 1 FROM command_states s WHERE s.conversation_id = c.conversation_id
                         AND s.status IN ('dispatching', 'running'))
             FROM conversations c LEFT JOIN projects p ON p.project_id = c.project_id
             WHERE c.conversation_id = ?1",
            params![id.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?)),
        )
        .optional()?;
    let Some((title, project_id, project, running)) = row else {
        return Err(OpError::not_found("conversation not found"));
    };
    let (Some(project_id), Some(project)) = (project_id, project) else {
        return Err(OpError::invalid("publish needs a chat in a project"));
    };

    Ok(Chat {
        title,
        project: PathBuf::from(project),
        project_id: ProjectId(parse_uuid(&project_id)?),
        running,
        worktree: live_worktree_of(conn, id)?,
    })
}
