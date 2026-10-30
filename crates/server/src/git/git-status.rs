use std::path::Path;

use markhor_contract::git_status::{FetchState, GitStatusReply, PrSummary};
use markhor_contract::ids::EnvironmentId;

use crate::git::chat::Chat;
use crate::git::command::{READ_STEP, Tool, run};
use crate::git::remote::{default_branch, push_remote};
use crate::git::repo::{is_not_a_repo, not_a_repo, unpushed};
use crate::git::status_parse::{StatusFacts, parse_status};
use crate::op_error::OpError;

const STATUS_ARGS: [&str; 5] = [
    "status",
    "--porcelain=v2",
    "--branch",
    "-z",
    "--untracked-files=all",
];

/* one status call, no diff bodies */
pub async fn read_status(dir: &Path) -> Result<StatusFacts, OpError> {
    let output = run(Tool::Git, dir, &STATUS_ARGS, READ_STEP).await?;

    if !output.success {
        if is_not_a_repo(&output.stderr) || !dir.is_dir() {
            return Err(not_a_repo());
        }

        return Err(crate::git::action_run::refuse(Tool::Git, dir, &STATUS_ARGS, &output).await);
    }

    Ok(parse_status(&output.stdout))
}

/* a push remote the caller already resolved for this branch */
pub struct ResolvedRemote {
    pub branch: Option<String>,
    pub remote: Option<String>,
}

pub struct ReplyParts {
    pub fetch: FetchState,
    pub pr: Option<PrSummary>,
    pub pr_unavailable: Option<markhor_contract::git_status::PrUnavailable>,
    pub resolved: Option<ResolvedRemote>,
}

/* the bar's data; PR fields come from the caller */
pub async fn status_reply(
    environment_id: EnvironmentId,
    chat: &Chat,
    parts: ReplyParts,
) -> Result<GitStatusReply, OpError> {
    let dir = chat.folder();
    let facts = read_status(&dir).await?;
    let remote = match (parts.resolved, &facts.branch) {
        (Some(known), branch) if &known.branch == branch => known.remote,
        (_, Some(branch)) => push_remote(&dir, branch).await?,
        (_, None) => None,
    };
    let default = default_branch(&dir, remote.as_deref()).await?;
    let base_branch = base_of(chat, &facts, default.as_deref());
    let unpushed = unpushed_count(&dir, &facts, &base_branch).await;
    let pr = parts
        .pr
        .or_else(|| recorded_pr(chat, facts.branch.as_deref()));

    Ok(GitStatusReply {
        environment_id,
        conversation_id: chat.id,
        folder: dir.to_string_lossy().into_owned(),
        branch: facts.branch,
        base_branch,
        default_branch: default,
        detached: facts.detached,
        no_commits: facts.no_commits,
        remote,
        upstream: facts.upstream,
        ahead: facts.ahead,
        behind: facts.behind,
        uncommitted: facts.changed,
        unpushed,
        files: facts.files,
        files_truncated: usize::try_from(facts.changed)
            .is_ok_and(|n| n > markhor_contract::git_status::STATUS_FILE_CAP),
        pr,
        pr_unavailable: parts.pr_unavailable,
        fetch: parts.fetch,
    })
}

fn base_of(chat: &Chat, facts: &StatusFacts, default: Option<&str>) -> String {
    if let Some(worktree) = &chat.worktree {
        return worktree.base_branch.clone();
    }

    default
        .map(str::to_owned)
        .or_else(|| facts.branch.clone())
        .unwrap_or_else(|| "HEAD".to_owned())
}

/* ahead of upstream, else past the base; null when git cannot tell */
async fn unpushed_count(dir: &Path, facts: &StatusFacts, base: &str) -> Option<u32> {
    if facts.no_commits {
        return Some(0);
    }

    if facts.upstream.is_some() {
        return facts.ahead;
    }

    let branch = facts.branch.as_deref()?;

    match unpushed(dir, branch, base).await {
        Ok(count) => Some(count),
        Err(error) => {
            tracing::debug!(%error, "unpushed count unavailable");

            None
        }
    }
}

fn recorded_pr(chat: &Chat, branch: Option<&str>) -> Option<PrSummary> {
    let worktree = chat
        .worktree
        .as_ref()
        .filter(|row| Some(row.branch.as_str()) == branch)?;

    Some(PrSummary {
        number: worktree.pr_number?,
        url: worktree.pr_url.clone()?,
        state: None,
        checks: None,
        head: None,
    })
}
