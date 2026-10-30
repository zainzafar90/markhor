use markhor_contract::git_action::{GitActionKind, GitActionReply, GitPhase, GitPrBody};
use markhor_contract::git_status::{PrState, PrSummary};
use markhor_contract::ids::{ConversationId, EnvironmentId};

use crate::git::chat::{Chat, GitCtx};
use crate::git::gh::{open_pr, require_gh};
use crate::git::pr_body::pr_body;
use crate::git::pr_read::find_pr;
use crate::git::progress::phase;
use crate::git::publish_record::record_open_pr;
use crate::git::remote::{default_branch, is_github_remote, push_remote};
use crate::git::reply::{action_reply, with_pr};
use crate::git::repo::require_repo;
use crate::git::status::read_status;
use crate::op_error::OpError;
use crate::worktree::pr_base::pr_base;

pub async fn pr_action(
    ctx: GitCtx<'_>,
    id: ConversationId,
    body: GitPrBody,
) -> Result<GitActionReply, OpError> {
    let (chat, _guard) = ctx.begin(id).await?;
    let dir = chat.folder();

    require_repo(&dir).await?;

    let facts = read_status(&dir).await?;
    let Some(branch) = facts.branch.clone() else {
        return Err(OpError::rejected(
            markhor_contract::reply::ErrorCode::DetachedHead,
            "HEAD is detached; switch to a branch first",
        ));
    };
    let remote = push_remote(&dir, &branch).await?;
    let on_github = match &remote {
        Some(remote) => is_github_remote(&dir, remote).await?,
        None => false,
    };

    if !on_github {
        return Err(OpError::invalid("a pull request needs a GitHub remote"));
    }

    require_gh(&dir).await?;

    if let Some(pr) = open_one(&dir, &branch).await? {
        record_open_pr(ctx.store, chat.worktree.as_ref(), &dir, &pr).await?;

        return Ok(reply(ctx.env(), &chat, &branch, false, pr));
    }

    let base = base_branch(&chat, &dir, remote.as_deref()).await?;

    if facts.upstream.is_none() || facts.ahead.unwrap_or(0) > 0 {
        return Err(OpError::invalid(
            "push the branch before opening a pull request",
        ));
    }

    let title = body.title.unwrap_or_else(|| chat.title.clone());
    let text = match body.body.filter(|text| !text.trim().is_empty()) {
        Some(text) => text,
        None => pr_body(&dir, &base, &branch, &title).await?,
    };
    let created = phase(
        ctx.store,
        id,
        GitActionKind::OpenPr,
        GitPhase::Pr,
        open_pr(&dir, &branch, &base, &title, &text),
    )
    .await?;

    record_open_pr(ctx.store, chat.worktree.as_ref(), &dir, &created).await?;

    Ok(reply(ctx.env(), &chat, &branch, true, created))
}

/* a closed PR does not count; a new one may follow */
pub async fn open_one(dir: &std::path::Path, branch: &str) -> Result<Option<PrSummary>, OpError> {
    Ok(find_pr(dir, branch)
        .await?
        .filter(|pr| pr.state != Some(PrState::Closed)))
}

pub async fn base_branch(
    chat: &Chat,
    dir: &std::path::Path,
    remote: Option<&str>,
) -> Result<String, OpError> {
    if let Some(worktree) = &chat.worktree {
        return pr_base(dir, &worktree.base_branch).await;
    }

    default_branch(dir, remote)
        .await?
        .ok_or_else(|| OpError::invalid("cannot tell which branch the pull request targets"))
}

fn reply(
    environment_id: EnvironmentId,
    chat: &Chat,
    branch: &str,
    done: bool,
    pr: PrSummary,
) -> GitActionReply {
    let reply = action_reply(
        environment_id,
        chat.id,
        GitActionKind::OpenPr,
        done,
        Some(branch.to_owned()),
    );

    with_pr(reply, pr.url, pr.number)
}
