use zenro_contract::git_action::{
    GitActionKind, GitActionReply, GitMergeBody, GitMergeOptions, GitPhase, MergeMethod,
};
use zenro_contract::git_status::{ChecksSummary, PrState, PrSummary};
use zenro_contract::ids::ConversationId;
use zenro_contract::worktree::{WorktreeKind, WorktreeState};

use crate::git::action_run::step;
use crate::git::branch_guard::require_confirmed;
use crate::git::chat::{Chat, GitCtx, load_chat};
use crate::git::command::Tool;
use crate::git::gh::require_gh;
use crate::git::merge_method::{choose, flag, last_used, options_for, read_repo, remember};
use crate::git::merge_pin::{no_pr_for_branch, require_seen_head, require_seen_number};
use crate::git::pr_target::find_target;
use crate::git::progress::phase;
use crate::git::reply::{action_reply, queued, with_pr};
use crate::git::repo::current_branch;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::worktree::row::{change_state, find_worktree};

/* read-only: the menu's methods and default, no folder lock */
pub async fn merge_options(store: &Store, id: ConversationId) -> Result<GitMergeOptions, OpError> {
    let dir = load_chat(store, id).await?.folder();

    require_gh(&dir).await?;

    options_for(store, &dir).await
}

/* the host merges, with a method the repo allows right now */
pub async fn merge_action(
    ctx: GitCtx<'_>,
    id: ConversationId,
    body: GitMergeBody,
) -> Result<GitActionReply, OpError> {
    let (chat, _guard) = ctx.begin(id).await?;
    let dir = chat.folder();
    let Some(branch) = open_branch(&chat, &dir).await? else {
        return Err(OpError::invalid(
            "HEAD is detached; there is no branch to merge",
        ));
    };

    require_gh(&dir).await?;

    let Some(target) = find_target(&dir, &branch).await? else {
        return Err(no_pr_for_branch());
    };

    require_seen_number(&target, &body)?;

    let pr = target.summary;

    match pr.state {
        Some(PrState::Merged) => {
            mark_merged(ctx, &chat, &target.branch).await?;

            return Ok(reply(ctx, &chat, &branch, false, &pr));
        }
        Some(PrState::Closed) => return Err(OpError::invalid("the pull request is closed")),
        Some(PrState::Draft) => {
            return Err(OpError::invalid(
                "the pull request is a draft; mark it ready first",
            ));
        }
        _ => {}
    }

    require_seen_head(&target.head, &body)?;

    let repo = read_repo(&dir).await?;
    let last = last_used(ctx.store, &repo.repo).await?;
    let method = choose(&repo.allowed, body.method, last)?;

    if let Some(question) = checks_question(pr.checks) {
        require_confirmed(body.confirmed, question)?;
    }

    let number = pr.number.to_string();
    let merge = async {
        step(
            Tool::Gh,
            &dir,
            &[
                "pr",
                "merge",
                &number,
                flag(method),
                "--match-head-commit",
                &body.head,
            ],
        )
        .await
    };

    phase(ctx.store, id, GitActionKind::Merge, GitPhase::Merge, merge).await?;
    remember_method(ctx, &repo.repo, method).await;

    if !host_merged(&dir, &target.branch).await {
        return Ok(queued(reply(ctx, &chat, &branch, true, &pr)));
    }

    mark_merged(ctx, &chat, &target.branch).await?;

    Ok(reply(ctx, &chat, &branch, true, &pr))
}

/* auto-merge and merge queues leave the PR open */
async fn host_merged(dir: &std::path::Path, branch: &str) -> bool {
    match find_target(dir, branch).await {
        Ok(Some(target)) => target.summary.state == Some(PrState::Merged),
        Ok(None) => false,
        Err(error) => {
            tracing::warn!(%error, "could not confirm the merge; reporting it as queued");

            false
        }
    }
}

/* the merge happened; a lost preference must not undo that */
async fn remember_method(ctx: GitCtx<'_>, repo: &str, method: MergeMethod) {
    if let Err(error) = remember(ctx.store, repo, method).await {
        tracing::warn!(%repo, %error, "could not remember the merge method");
    }
}

fn checks_question(checks: Option<ChecksSummary>) -> Option<String> {
    match checks {
        Some(ChecksSummary::Failing) => Some("Checks are failing. Merge anyway?".to_owned()),
        Some(ChecksSummary::Pending) => Some("Checks are still running. Merge anyway?".to_owned()),
        _ => None,
    }
}

async fn open_branch(chat: &Chat, dir: &std::path::Path) -> Result<Option<String>, OpError> {
    if let Some(worktree) = chat
        .worktree
        .as_ref()
        .filter(|row| row.kind == WorktreeKind::Folder)
    {
        return Ok(Some(worktree.branch.clone()));
    }

    Ok(current_branch(dir).await?)
}

/* the chat's worktree record follows its PR */
async fn mark_merged(ctx: GitCtx<'_>, chat: &Chat, branch: &str) -> Result<(), OpError> {
    let Some(worktree) = chat.worktree.clone().filter(|row| row.branch == branch) else {
        return Ok(());
    };
    let meta = ctx.store.meta();

    ctx.store
        .write(move |tx| {
            let current = find_worktree(tx, worktree.worktree_id)?;

            match current {
                Some(row) if row.state == WorktreeState::Active => {
                    change_state(tx, meta, &row, WorktreeState::Merged).map(|_| ())
                }
                _ => Ok(()),
            }
        })
        .await?;

    Ok(())
}

fn reply(ctx: GitCtx<'_>, chat: &Chat, branch: &str, done: bool, pr: &PrSummary) -> GitActionReply {
    let reply = action_reply(
        ctx.env(),
        chat.id,
        GitActionKind::Merge,
        done,
        Some(branch.to_owned()),
    );

    with_pr(reply, pr.url.clone(), pr.number)
}

#[cfg(test)]
mod tests {
    use zenro_contract::reply::ErrorCode;

    use super::*;

    #[test]
    fn only_failing_or_pending_checks_ask_first() {
        assert!(checks_question(Some(ChecksSummary::Failing)).is_some());
        assert!(checks_question(Some(ChecksSummary::Pending)).is_some());
        assert!(checks_question(Some(ChecksSummary::Passing)).is_none());
        assert!(checks_question(Some(ChecksSummary::NoChecks)).is_none());
        assert!(checks_question(None).is_none());
    }

    #[test]
    fn a_confirmed_merge_skips_the_question() {
        let asked = require_confirmed(false, "Sure?".to_owned());

        assert!(matches!(
            asked,
            Err(OpError::Rejected {
                code: ErrorCode::ConfirmRequired,
                ..
            })
        ));
        assert!(require_confirmed(true, "Sure?".to_owned()).is_ok());
    }
}
