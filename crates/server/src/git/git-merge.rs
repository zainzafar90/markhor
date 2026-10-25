use zenro_contract::git_action::{GitActionKind, GitActionReply, GitMergeBody, GitPhase};
use zenro_contract::git_status::{ChecksSummary, PrState, PrSummary};
use zenro_contract::ids::ConversationId;
use zenro_contract::worktree::{Worktree, WorktreeState};

use crate::git::action_run::step;
use crate::git::branch_guard::require_confirmed;
use crate::git::chat::{Chat, GitCtx};
use crate::git::command::Tool;
use crate::git::gh::{repo_merge_flag, require_gh};
use crate::git::pr_read::find_pr;
use crate::git::progress::phase;
use crate::git::repo::current_branch;
use crate::op_error::OpError;
use crate::worktree::row::change_state;

/* the host merges, with the method the repo allows */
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

    let Some(pr) = find_pr(&dir, &branch).await? else {
        return Err(OpError::invalid("this branch has no pull request to merge"));
    };

    match pr.state {
        Some(PrState::Merged) => {
            mark_merged(ctx, &chat).await?;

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

    if let Some(question) = checks_question(pr.checks) {
        require_confirmed(body.confirmed, question)?;
    }

    let number = pr.number.to_string();
    let flag = repo_merge_flag(&dir).await?;
    let merge = async { step(Tool::Gh, &dir, &["pr", "merge", &number, flag]).await };

    phase(ctx.store, id, GitActionKind::Merge, GitPhase::Merge, merge).await?;
    mark_merged(ctx, &chat).await?;

    Ok(reply(ctx, &chat, &branch, true, &pr))
}

fn checks_question(checks: Option<ChecksSummary>) -> Option<String> {
    match checks {
        Some(ChecksSummary::Failing) => Some("Checks are failing. Merge anyway?".to_owned()),
        Some(ChecksSummary::Pending) => Some("Checks are still running. Merge anyway?".to_owned()),
        _ => None,
    }
}

async fn open_branch(chat: &Chat, dir: &std::path::Path) -> Result<Option<String>, OpError> {
    if let Some(worktree) = &chat.worktree {
        return Ok(Some(worktree.branch.clone()));
    }

    Ok(current_branch(dir).await?)
}

/* the chat's worktree record follows its PR */
async fn mark_merged(ctx: GitCtx<'_>, chat: &Chat) -> Result<(), OpError> {
    let Some(worktree) = chat.worktree.clone().filter(is_active) else {
        return Ok(());
    };
    let meta = ctx.store.meta();

    ctx.store
        .write(move |tx| change_state(tx, meta, &worktree, WorktreeState::Merged))
        .await?;

    Ok(())
}

fn is_active(worktree: &Worktree) -> bool {
    worktree.state == WorktreeState::Active
}

fn reply(ctx: GitCtx<'_>, chat: &Chat, branch: &str, done: bool, pr: &PrSummary) -> GitActionReply {
    GitActionReply {
        environment_id: ctx.env(),
        conversation_id: chat.id,
        action: GitActionKind::Merge,
        done,
        branch: Some(branch.to_owned()),
        commit: None,
        pr_url: Some(pr.url.clone()),
        pr_number: Some(pr.number),
    }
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
