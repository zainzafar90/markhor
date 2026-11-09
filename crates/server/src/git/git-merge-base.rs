use std::path::Path;

use markhor_contract::git_action::{GitActionKind, GitActionReply, GitMergeBaseBody, GitPhase};
use markhor_contract::ids::ConversationId;
use markhor_contract::worktree::{Worktree, WorktreeKind, WorktreeState};

use crate::git::action_run::git_step;
use crate::git::chat::{Chat, GitCtx, load_chat, lock_with_project};
use crate::git::command::{READ_STEP, Tool, run};
use crate::git::merge::mark_merged;
use crate::git::progress::phase;
use crate::git::reply::{action_reply, with_commit};
use crate::git::repo::{
    branch_exists, commit_of, current_branch, merged_into_base, remote_branch_exists, uncommitted,
};
use crate::op_error::OpError;

fn merge_target(chat: &Chat) -> Result<Worktree, OpError> {
    chat.worktree
        .clone()
        .filter(|row| row.kind == WorktreeKind::Folder && row.state == WorktreeState::Active)
        .ok_or_else(|| OpError::invalid("only an active worktree chat merges into its base"))
}

/* remote base lands in its local branch; a commit has none */
async fn local_target(project: &Path, base: &str) -> Result<String, OpError> {
    if branch_exists(project, base).await? {
        return Ok(base.to_owned());
    }

    match base.split_once('/') {
        Some((_, short))
            if remote_branch_exists(project, base).await?
                && branch_exists(project, short).await? =>
        {
            Ok(short.to_owned())
        }
        _ => Err(OpError::invalid(format!(
            "{base} has no local branch to merge into. Merge it another way."
        ))),
    }
}

/* base must be checked out and clean */
async fn require_base_ready(project: &Path, base: &str) -> Result<(), OpError> {
    if current_branch(project).await?.as_deref() != Some(base) {
        return Err(OpError::invalid(format!(
            "{base} is not checked out in the project folder. Switch to it first."
        )));
    }

    if uncommitted(project).await? > 0 {
        return Err(OpError::invalid(
            "the project folder has changes. Commit or stash them first.",
        ));
    }

    Ok(())
}

async fn abort_merge(project: &Path) {
    match run(Tool::Git, project, &["merge", "--abort"], READ_STEP).await {
        Ok(output) if output.success => {}
        Ok(output) => tracing::info!(stderr = %output.stderr, "no merge to abort"),
        Err(error) => tracing::warn!(%error, "could not abort the failed merge"),
    }
}

/* a conflict leaves the base untouched */
pub async fn merge_base_action(
    ctx: GitCtx<'_>,
    id: ConversationId,
    body: GitMergeBaseBody,
) -> Result<GitActionReply, OpError> {
    let chat = load_chat(ctx.store, id).await?;
    let _guards = lock_with_project(&ctx, &chat).await?;
    let chat = load_chat(ctx.store, id).await?;
    let worktree = merge_target(&chat)?;
    let dir = chat.folder();
    let branch = worktree.branch.clone();
    let reply = |done: bool| {
        action_reply(
            ctx.env(),
            id,
            GitActionKind::Merge,
            done,
            Some(branch.clone()),
        )
    };

    if uncommitted(&dir).await? > 0 {
        return Err(OpError::invalid(
            "the worktree has changes. Commit or discard them first.",
        ));
    }

    if worktree.base_branch != body.base {
        return Err(OpError::invalid(
            "the base branch changed since you looked. Refresh and check it again.",
        ));
    }

    let head = commit_of(&dir, &branch).await?;

    let target = local_target(&chat.project, &worktree.base_branch).await?;
    let base = target.as_str();
    let landed = merged_into_base(&dir, &branch, base, &worktree.base_commit).await?;

    if landed {
        mark_merged(ctx, &chat, &branch).await?;

        return Ok(reply(false));
    }

    if head == worktree.base_commit {
        return Ok(reply(false));
    }

    require_base_ready(&chat.project, base).await?;

    let reference = format!("refs/heads/{branch}");
    let merge = async {
        let merged = git_step(&chat.project, &["merge", "--no-edit", &reference]).await;

        if merged.is_err() {
            abort_merge(&chat.project).await;
        }

        merged
    };

    phase(ctx.store, id, GitActionKind::Merge, GitPhase::Merge, merge).await?;
    mark_merged(ctx, &chat, &branch).await?;

    Ok(with_commit(
        reply(true),
        commit_of(&chat.project, "HEAD").await?,
    ))
}
