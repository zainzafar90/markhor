use std::path::{Path, PathBuf};

use zenro_contract::git::{PublishBody, PublishReply};
use zenro_contract::git_action::{GitActionKind, GitPhase};
use zenro_contract::git_status::PrSummary;
use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::{Worktree, WorktreeKind};

use crate::git::branch_guard::require_confirmed;
use crate::git::chat::{Chat, GitCtx};
use crate::git::gh::{create_github_repo, open_pr, require_gh};
use crate::git::message::checked_message;
use crate::git::pr_body::pr_body;
use crate::git::pr_read::find_pr;
use crate::git::progress::phase;
use crate::git::publish_record::{branch_record, record_published};
use crate::git::publish_steps::{ahead_of, check_out, commit_all, push};
use crate::git::remote::{default_branch, is_github_remote, push_remote};
use crate::git::repo::{commit_of, current_branch, has_remote, require_repo};
use crate::op_error::OpError;
use crate::worktree::add::branch_for;
use crate::worktree::pr_base::pr_base;

const ACTION: GitActionKind = GitActionKind::Publish;

/* each step skips itself when already done */
pub async fn publish_chat(
    ctx: GitCtx<'_>,
    conversation_id: ConversationId,
    body: PublishBody,
) -> Result<PublishReply, OpError> {
    let message = checked_message(body.message)?;
    let (chat, _guard) = ctx.begin(conversation_id).await?;

    require_repo(&chat.project).await?;
    confirm_switch(&chat, body.confirmed).await?;

    let worktree = match chat.worktree.clone() {
        Some(worktree) => worktree,
        None => {
            let recorded = branch_record(ctx.store, chat.id, chat.project_id, &chat.project);

            recorded.await?
        }
    };
    let dir = PathBuf::from(&worktree.path);

    require_repo(&dir).await?;

    let moved = check_out(&dir, &worktree.branch);

    phase(ctx.store, chat.id, ACTION, GitPhase::Branch, moved).await?;

    let commit_step = commit_all(&dir, message.as_deref(), &chat.title);
    let committed = phase(ctx.store, chat.id, ACTION, GitPhase::Commit, commit_step).await?;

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
    let remote = remote_of(&dir, &worktree.branch).await?;
    let sending = push(&dir, &remote, &worktree.branch);
    let pushed = phase(ctx.store, chat.id, ACTION, GitPhase::Push, sending).await?;
    let pr = pr_step(ctx, &chat, &dir, &worktree, &remote).await?;
    let commit = commit_of(&dir, &worktree.branch).await?;
    let pr_url = pr.as_ref().map(|pr| pr.url.clone());
    let pr_number = pr.as_ref().map(|pr| pr.number);
    let changed = committed
        || pushed
        || published_repo_url.is_some()
        || pr_url != worktree.pr_url
        || pr_number != worktree.pr_number;

    if changed {
        record_published(
            ctx.store,
            &worktree,
            commit.clone(),
            pr_url.clone(),
            pr_number,
        )
        .await?;
    }

    Ok(PublishReply {
        environment_id: ctx.env(),
        conversation_id,
        worktree_id: worktree.worktree_id,
        branch: worktree.branch,
        commit,
        pr_url,
        pr_number,
        published_repo_url,
    })
}

/* publish may move the project folder's branch; the user says yes first */
async fn confirm_switch(chat: &Chat, confirmed: bool) -> Result<(), OpError> {
    let own_folder = chat
        .worktree
        .as_ref()
        .is_some_and(|worktree| worktree.kind == WorktreeKind::Folder);

    if own_folder {
        return Ok(());
    }

    let own = chat
        .worktree
        .as_ref()
        .map_or_else(|| branch_for(chat.id), |worktree| worktree.branch.clone());
    let current = current_branch(&chat.project).await?;

    if current.as_deref() == Some(own.as_str()) {
        return Ok(());
    }

    let from = current.as_deref().unwrap_or("a detached HEAD");
    let question = format!(
        "Publish will switch {} from {from} to {own}. Continue?",
        chat.project.display()
    );

    require_confirmed(confirmed, question)
}

async fn remote_of(dir: &Path, branch: &str) -> Result<String, OpError> {
    push_remote(dir, branch)
        .await?
        .ok_or_else(|| OpError::invalid("the repository has no remote to push to"))
}

/* a PR only where the remote is GitHub */
async fn pr_step(
    ctx: GitCtx<'_>,
    chat: &Chat,
    dir: &Path,
    worktree: &Worktree,
    remote: &str,
) -> Result<Option<PrSummary>, OpError> {
    if !is_github_remote(dir, remote).await? {
        return Ok(None);
    }

    require_gh(dir).await?;

    let found = find_pr(dir, &worktree.branch)
        .await?
        .filter(|pr| pr.state != Some(zenro_contract::git_status::PrState::Closed));

    if found.is_some() {
        return Ok(found);
    }

    let (branch, title) = (&worktree.branch, &chat.title);
    let base = match pr_base(dir, &worktree.base_branch).await? {
        Some(name) => name,
        None => default_branch(dir, Some(remote))
            .await?
            .ok_or_else(|| OpError::invalid("cannot tell which branch the pull request targets"))?,
    };
    let text = pr_body(dir, &base, branch, title).await?;
    let opening = open_pr(dir, branch, &base, title, &text);

    phase(ctx.store, chat.id, ACTION, GitPhase::Pr, opening)
        .await
        .map(Some)
}
