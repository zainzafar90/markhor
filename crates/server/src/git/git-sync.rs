use std::path::Path;

use markhor_contract::git_action::{GitActionKind, GitActionReply, GitPhase, GitSyncBody};
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;

use crate::git::action_run::{git_step, refuse};
use crate::git::chat::GitCtx;
use crate::git::command::{PUBLISH_STEP, Tool, run};
use crate::git::progress::phase;
use crate::git::remote::{fetch_remote, push_remote};
use crate::git::reply::{action_reply, with_commit};
use crate::git::repo::{commit_of, require_repo};
use crate::git::status::read_status;
use crate::git::status_parse::StatusFacts;
use crate::op_error::OpError;

const OVERWRITE: &[&str] = &["would be overwritten", "commit your changes or stash"];

/* empty body so the route validates */
pub async fn fetch_action(
    ctx: GitCtx<'_>,
    id: ConversationId,
    _body: GitSyncBody,
) -> Result<GitActionReply, OpError> {
    let (chat, _guard) = ctx.begin(id).await?;
    let dir = chat.folder();

    require_repo(&dir).await?;

    let facts = read_status(&dir).await?;
    let branch = named_branch(&facts)?;
    let pushed = push_remote(&dir, &branch).await?;
    let Some(remote) = fetch_remote(&dir, &branch, pushed).await? else {
        return Err(OpError::invalid("this folder has no remote to fetch from"));
    };

    phase(
        ctx.store,
        id,
        GitActionKind::Fetch,
        GitPhase::Fetch,
        fetch(&dir, &remote),
    )
    .await?;

    Ok(action_reply(
        ctx.env(),
        id,
        GitActionKind::Fetch,
        true,
        Some(branch),
    ))
}

/* fast-forward only; git refuses conflicting files */
pub async fn pull_action(
    ctx: GitCtx<'_>,
    id: ConversationId,
    _body: GitSyncBody,
) -> Result<GitActionReply, OpError> {
    let (chat, _guard) = ctx.begin(id).await?;
    let dir = chat.folder();

    require_repo(&dir).await?;

    let facts = read_status(&dir).await?;
    let branch = named_branch(&facts)?;
    let upstream = upstream_of(&facts)?;

    if let Some(remote) = fetch_remote(&dir, &branch, None).await? {
        let work = fetch(&dir, &remote);

        phase(ctx.store, id, GitActionKind::Pull, GitPhase::Fetch, work).await?;
    }

    let facts = read_status(&dir).await?;
    let reply = |done| {
        action_reply(
            ctx.env(),
            id,
            GitActionKind::Pull,
            done,
            Some(branch.clone()),
        )
    };

    if facts.behind.unwrap_or(0) == 0 {
        return Ok(reply(false));
    }

    if facts.ahead.unwrap_or(0) > 0 {
        return Err(OpError::rejected(
            ErrorCode::GitFailed,
            "this branch and its upstream both have new commits; pull only fast-forwards",
        ));
    }

    let work = fast_forward(&dir, &upstream);

    phase(ctx.store, id, GitActionKind::Pull, GitPhase::Pull, work).await?;

    Ok(with_commit(reply(true), commit_of(&dir, &branch).await?))
}

fn named_branch(facts: &StatusFacts) -> Result<String, OpError> {
    facts.branch.clone().ok_or_else(|| {
        OpError::rejected(ErrorCode::DetachedHead, "switch to a branch before syncing")
    })
}

/* a leading dash reads as a merge option */
fn upstream_of(facts: &StatusFacts) -> Result<String, OpError> {
    match facts.upstream.as_deref() {
        Some(name) if !name.starts_with('-') => Ok(name.to_owned()),
        _ => Err(OpError::invalid(
            "this branch has no upstream; push it first to set one",
        )),
    }
}

async fn fetch(dir: &Path, remote: &str) -> Result<(), OpError> {
    git_step(dir, &["fetch", "--quiet", "--no-tags", "--", remote])
        .await
        .map(|_| ())
}

async fn fast_forward(dir: &Path, upstream: &str) -> Result<(), OpError> {
    let args = ["merge", "--ff-only", "--no-edit", upstream];
    let output = run(Tool::Git, dir, &args, PUBLISH_STEP).await?;

    if output.success {
        return Ok(());
    }

    let text = format!("{}\n{}", output.stdout, output.stderr).to_lowercase();

    if OVERWRITE.iter().any(|needle| text.contains(needle)) {
        return Err(OpError::rejected(
            ErrorCode::GitFailed,
            "local changes would be overwritten by the pull; commit or stash them first",
        )
        .with_detail(crate::git::failure::tail(&output.stdout, &output.stderr)));
    }

    Err(refuse(Tool::Git, dir, &args, &output).await)
}

#[cfg(test)]
#[path = "git-sync-tests.rs"]
mod tests;
