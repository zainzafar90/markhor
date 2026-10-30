use std::path::Path;

use markhor_contract::event::Event;
use markhor_contract::git_status::PrSummary;
use markhor_contract::ids::{ConversationId, ProjectId, WorktreeId};
use markhor_contract::worktree::{Worktree, WorktreeFacts, WorktreeKind, WorktreePublished};

use crate::conversation::create::chat_event;
use crate::git::repo::{commit_of, current_branch};
use crate::journal::append::{append, now};
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::add::branch_for;
use crate::worktree::row::{find_worktree, insert_worktree, live_worktree_of, store_pr};

/* recorded before checkout; a retry finds it */
pub async fn branch_record(
    store: &Store,
    conversation_id: ConversationId,
    project_id: ProjectId,
    project: &Path,
) -> Result<Worktree, OpError> {
    let Some(base_branch) = current_branch(project).await? else {
        return Err(OpError::invalid(
            "the project has a detached HEAD; check out a branch first",
        ));
    };
    let facts = WorktreeFacts {
        worktree_id: WorktreeId::new_v7(),
        project_id,
        kind: WorktreeKind::Branch,
        path: project.to_string_lossy().into_owned(),
        branch: branch_for(conversation_id),
        base_branch,
        base_commit: commit_of(project, "HEAD").await?,
    };
    let meta = store.meta();

    store
        .write(move |tx| {
            if let Some(existing) = live_worktree_of(tx, conversation_id)? {
                return Ok(existing);
            }

            let at = now(tx)?;

            insert_worktree(tx, conversation_id, &facts, &at)?;
            append(
                tx,
                meta,
                &at,
                chat_event(conversation_id, Event::WorktreeCreated(facts.clone())),
            )?;

            find_worktree(tx, facts.worktree_id)?
                .ok_or_else(|| OpError::Persistence("branch record vanished".to_owned()))
        })
        .await
}

pub async fn record_published(
    store: &Store,
    worktree: &Worktree,
    commit: String,
    pr_url: Option<String>,
    pr_number: Option<u64>,
) -> Result<(), OpError> {
    let meta = store.meta();
    let worktree_id = worktree.worktree_id;
    let conversation_id = worktree.conversation_id;

    store
        .write(move |tx| {
            store_pr(tx, worktree_id, pr_url.as_deref(), pr_number)?;

            let event = Event::WorktreePublished(WorktreePublished {
                worktree_id,
                commit,
                pr_url,
                pr_number,
            });

            append(tx, meta, &now(tx)?, chat_event(conversation_id, event))?;

            Ok(())
        })
        .await
}

pub async fn record_open_pr(
    store: &Store,
    worktree: Option<&Worktree>,
    dir: &Path,
    pr: &PrSummary,
) -> Result<(), OpError> {
    let Some(worktree) = worktree else {
        return Ok(());
    };

    if worktree.pr_url.as_deref() == Some(pr.url.as_str()) && worktree.pr_number == Some(pr.number)
    {
        return Ok(());
    }

    record_published(
        store,
        worktree,
        commit_of(dir, "HEAD").await?,
        Some(pr.url.clone()),
        Some(pr.number),
    )
    .await
}
