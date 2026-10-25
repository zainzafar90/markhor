use std::path::Path;

use zenro_contract::git_action::{GitActionKind, GitActionReply, GitBranchBody, GitPhase};
use zenro_contract::git_status::{BRANCH_LIST_CAP, GitBranchList};
use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree::WorktreeKind;

use crate::git::action_run::git_step;
use crate::git::chat::{Chat, GitCtx, load_chat};
use crate::git::command::{READ_STEP, Tool, run};
use crate::git::progress::phase;
use crate::git::repo::{branch_exists, current_branch, require_repo};
use crate::op_error::OpError;

const MAX_NAME_CHARS: usize = 200;

pub async fn switch_branch(
    ctx: GitCtx<'_>,
    id: ConversationId,
    body: GitBranchBody,
) -> Result<GitActionReply, OpError> {
    let (chat, _guard) = ctx.begin(id).await?;
    let dir = project_folder(&chat)?;
    let name = valid_name(&dir, &body.name).await?;

    require_repo(&dir).await?;

    if !branch_exists(&dir, &name).await? {
        return Err(OpError::invalid(format!("there is no local branch {name}")));
    }

    if current_branch(&dir).await?.as_deref() == Some(name.as_str()) {
        return Ok(reply(ctx, id, GitActionKind::Switch, false, name));
    }

    /* the trailing -- keeps a stale ref from becoming a path checkout */
    let args = ["checkout", name.as_str(), "--"];
    let work = git_step(&dir, &args);

    phase(ctx.store, id, GitActionKind::Switch, GitPhase::Branch, work).await?;

    Ok(reply(ctx, id, GitActionKind::Switch, true, name))
}

pub async fn new_branch(
    ctx: GitCtx<'_>,
    id: ConversationId,
    body: GitBranchBody,
) -> Result<GitActionReply, OpError> {
    let (chat, _guard) = ctx.begin(id).await?;
    let dir = project_folder(&chat)?;
    let name = valid_name(&dir, &body.name).await?;

    require_repo(&dir).await?;

    if branch_exists(&dir, &name).await? {
        return Err(OpError::invalid(format!(
            "the branch {name} already exists"
        )));
    }

    let args = ["checkout", "-b", name.as_str()];
    let work = git_step(&dir, &args);

    phase(
        ctx.store,
        id,
        GitActionKind::NewBranch,
        GitPhase::Branch,
        work,
    )
    .await?;

    Ok(reply(ctx, id, GitActionKind::NewBranch, true, name))
}

/* local branches, newest commit first, filtered by q */
pub async fn list_branches(
    ctx: GitCtx<'_>,
    id: ConversationId,
    q: &str,
) -> Result<GitBranchList, OpError> {
    let chat = load_chat(ctx.store, id).await?;
    let dir = chat.folder();
    let args = [
        "for-each-ref",
        "--sort=-committerdate",
        "--format=%(refname:short)",
        "refs/heads/",
    ];
    let output = run(Tool::Git, &dir, &args, READ_STEP).await?;

    if !output.success {
        return Err(crate::git::repo::not_a_repo());
    }

    let needle = q.trim().to_lowercase();
    let mut branches: Vec<String> = output
        .stdout
        .lines()
        .filter(|name| needle.is_empty() || name.to_lowercase().contains(&needle))
        .take(BRANCH_LIST_CAP + 1)
        .map(str::to_owned)
        .collect();
    let truncated = branches.len() > BRANCH_LIST_CAP;

    branches.truncate(BRANCH_LIST_CAP);

    Ok(GitBranchList {
        environment_id: ctx.env(),
        conversation_id: id,
        current: current_branch(&dir).await?,
        branches,
        truncated,
    })
}

/* a worktree chat keeps its fixed branch */
fn project_folder(chat: &Chat) -> Result<std::path::PathBuf, OpError> {
    let own_folder = chat
        .worktree
        .as_ref()
        .is_some_and(|worktree| worktree.kind == WorktreeKind::Folder);

    if own_folder {
        return Err(OpError::rejected(
            ErrorCode::Unsupported,
            "a worktree chat keeps its own branch",
        ));
    }

    Ok(chat.project.clone())
}

/* no option-like names, no @{-1} shorthand, git's own rules last */
async fn valid_name(dir: &Path, name: &str) -> Result<String, OpError> {
    let name = name.trim();
    let bad = name.is_empty()
        || name.chars().count() > MAX_NAME_CHARS
        || name.starts_with('-')
        || name.contains("@{")
        || name.chars().any(|c| c.is_control() || c.is_whitespace());

    if bad {
        return Err(OpError::invalid("that is not a usable branch name"));
    }

    let output = run(
        Tool::Git,
        dir,
        &["check-ref-format", "--branch", name],
        READ_STEP,
    )
    .await?;

    if !output.success || output.stdout.trim() != name {
        return Err(OpError::invalid("that is not a usable branch name"));
    }

    Ok(name.to_owned())
}

fn reply(
    ctx: GitCtx<'_>,
    id: ConversationId,
    action: GitActionKind,
    done: bool,
    branch: String,
) -> GitActionReply {
    GitActionReply {
        environment_id: ctx.env(),
        conversation_id: id,
        action,
        done,
        branch: Some(branch),
        commit: None,
        pr_url: None,
        pr_number: None,
    }
}
