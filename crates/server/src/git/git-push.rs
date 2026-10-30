use markhor_contract::git_action::{GitActionKind, GitActionReply, GitPhase, GitPushBody};
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;

use crate::git::branch_guard::settle_branch;
use crate::git::chat::GitCtx;
use crate::git::progress::phase;
use crate::git::publish_steps::push;
use crate::git::remote::push_remote;
use crate::git::reply::{action_reply, with_commit};
use crate::git::repo::{commit_of, require_repo};
use crate::git::status::read_status;
use crate::op_error::OpError;

pub async fn push_action(
    ctx: GitCtx<'_>,
    id: ConversationId,
    body: GitPushBody,
) -> Result<GitActionReply, OpError> {
    let (chat, _guard) = ctx.begin(id).await?;
    let dir = chat.folder();

    require_repo(&dir).await?;

    let facts = read_status(&dir).await?;
    let answer = (body.confirmed, body.branch_off);
    let branch = settle_branch(ctx, &chat, &dir, &facts, GitActionKind::Push, answer).await?;

    let same_branch = facts.branch.as_deref() == Some(branch.as_str());

    if same_branch && facts.behind.unwrap_or(0) > 0 {
        return Err(OpError::rejected(
            ErrorCode::BehindUpstream,
            "the remote has commits this branch lacks; pull or rebase first",
        ));
    }

    let Some(remote) = push_remote(&dir, &branch).await? else {
        return Err(OpError::invalid(
            "this folder has no remote; use Publish to GitHub first",
        ));
    };
    let sent = phase(
        ctx.store,
        id,
        GitActionKind::Push,
        GitPhase::Push,
        push(&dir, &remote, &branch),
    )
    .await?;

    let commit = commit_of(&dir, &branch).await?;
    let reply = action_reply(ctx.env(), id, GitActionKind::Push, sent, Some(branch));

    Ok(with_commit(reply, commit))
}
