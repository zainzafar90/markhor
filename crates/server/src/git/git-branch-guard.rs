use std::path::Path;

use zenro_contract::git_action::{GitActionKind, GitPhase};
use zenro_contract::reply::ErrorCode;

use crate::git::chat::{Chat, GitCtx};
use crate::git::progress::phase;
use crate::git::publish_steps::check_out;
use crate::git::remote::{default_branch, push_remote};
use crate::git::status_parse::StatusFacts;
use crate::op_error::OpError;
use crate::worktree::add::branch_for;

pub fn require_confirmed(confirmed: bool, question: String) -> Result<(), OpError> {
    if confirmed {
        return Ok(());
    }

    Err(OpError::rejected(ErrorCode::ConfirmRequired, question))
}

/* the branch a commit or push lands on; asks before the default one */
pub async fn settle_branch(
    ctx: GitCtx<'_>,
    chat: &Chat,
    dir: &Path,
    facts: &StatusFacts,
    action: GitActionKind,
    answer: (bool, bool),
) -> Result<String, OpError> {
    let (confirmed, branch_off) = answer;
    let Some(branch) = facts.branch.clone() else {
        return Err(OpError::rejected(
            ErrorCode::DetachedHead,
            "HEAD is detached; switch to a branch first",
        ));
    };
    let remote = push_remote(dir, &branch).await.ok().flatten();

    if default_branch(dir, remote.as_deref()).await?.as_deref() != Some(branch.as_str()) {
        return Ok(branch);
    }

    if !branch_off {
        let question = format!("{branch} is the default branch. Do this on {branch} anyway?");

        require_confirmed(confirmed, question)?;

        return Ok(branch);
    }

    let own = branch_for(chat.id);
    let moved = check_out(dir, &own);

    phase(ctx.store, chat.id, action, GitPhase::Branch, moved).await?;

    Ok(own)
}
