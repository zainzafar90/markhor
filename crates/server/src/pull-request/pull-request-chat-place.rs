/* ported from T3 Code (MIT): apps/server/src/git/GitManager.ts resolvePullRequestWorktreeLocalBranchName */
use std::path::Path;
use std::time::Duration;

use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::pull_request_detail::PrHeader;
use markhor_contract::reply::ErrorCode;

use crate::git::command::{FETCH_STEP, Tool, ToolError, run};
use crate::git::repo::{branch_exists, commit_of, common_dir, current_branch, git};
use crate::op_error::OpError;
use crate::project::paths::path_text;
use crate::pull_request::chat_advance::{Advance, advance};
use crate::server_app::App;
use crate::worktree::branch_name::{ref_ok, slug, with_suffix};
use crate::worktree::config::load_config;
use crate::worktree::root::folder_for;

const FALLBACK_TRIES: u32 = 20;

/* the branch a pull request chat works on */
#[derive(Debug, PartialEq, Eq)]
pub struct Placement {
    pub branch: String,
    /* set for the pull request's own branch */
    pub tracks: Option<String>,
}

/* what the open asked for, to check a leftover folder against */
pub struct Wanted<'a> {
    pub header: &'a PrHeader,
    pub commit: &'a str,
    pub before: Option<&'a str>,
}

/* ours: the pr's own branch or a named fallback */
fn is_ours(branch: &str, header: &PrHeader) -> bool {
    branch == header.head_branch || branch.starts_with(&format!("markhor/pr-{}/", header.number))
}

fn refuse(code: ErrorCode, text: &str) -> OpError {
    OpError::rejected(code, text)
}

/* crashed open already made this chat's folder: checked, then moved */
pub async fn made_branch(
    app: &App,
    dir: &Path,
    project: ProjectId,
    chat: ConversationId,
    wanted: &Wanted<'_>,
) -> Result<Option<String>, OpError> {
    let config = app.store.read(|conn| load_config(conn)).await?;
    let folder = folder_for(dir, project, chat, &config)?.path()?;

    if !folder.join(".git").is_file() {
        return Ok(None);
    }

    if common_dir(&folder).await? != common_dir(dir).await? {
        return Err(refuse(
            ErrorCode::GitFailed,
            "the folder is another repository's",
        ));
    }

    let branch = match current_branch(&folder).await? {
        Some(branch) if is_ours(&branch, wanted.header) => branch,
        _ => {
            return Err(refuse(
                ErrorCode::GitBusy,
                "the folder is on another branch",
            ));
        }
    };
    let key = path_text(&folder)?;
    let _guard = app
        .worktrees
        .folders
        .acquire_or_busy(&key, Duration::from_secs(30))
        .await?;

    match advance(&folder, wanted.commit, wanted.before).await? {
        Advance::Left(reason) => Err(OpError::rejected(
            ErrorCode::GitBusy,
            format!("cannot move the checkout to the pull request head: {reason}"),
        )),
        Advance::Already | Advance::Moved => Ok(Some(branch)),
    }
}

/* a fork's head never lends its name */
pub async fn place(
    dir: &Path,
    remote: &str,
    header: &PrHeader,
    commit: &str,
) -> Result<Placement, OpError> {
    if is_base_branch(dir, remote, &header.head_branch, commit).await? {
        return Ok(Placement {
            branch: header.head_branch.clone(),
            tracks: Some(remote.to_owned()),
        });
    }

    Ok(Placement {
        branch: free_fallback(dir, header).await?,
        tracks: None,
    })
}

async fn is_base_branch(
    dir: &Path,
    remote: &str,
    name: &str,
    commit: &str,
) -> Result<bool, OpError> {
    if !ref_ok(name) || branch_exists(dir, name).await? {
        return Ok(false);
    }

    let tracking = format!("refs/remotes/{remote}/{name}");
    let refspec = format!("+refs/heads/{name}:{tracking}");
    let args = ["fetch", "--no-tags", "--quiet", "--", remote, &refspec];
    let fetched = run(Tool::Git, dir, &args, FETCH_STEP).await?;

    if !fetched.success {
        return Ok(false);
    }

    match commit_of(dir, &tracking).await {
        Ok(tip) => Ok(tip == commit),
        Err(ToolError::Failed(_)) => Ok(false),
        Err(other) => Err(other.into()),
    }
}

async fn free_fallback(dir: &Path, header: &PrHeader) -> Result<String, OpError> {
    let tail = slug(&header.head_branch).unwrap_or_else(|| "head".to_owned());
    let first = format!("markhor/pr-{}/{tail}", header.number);

    for attempt in 1..=FALLBACK_TRIES {
        let name = with_suffix(&first, attempt);

        if !branch_exists(dir, &name).await? {
            return Ok(name);
        }
    }

    Err(OpError::invalid("could not find a free branch name"))
}

/* config only; nothing is pushed */
pub async fn track(folder: &Path, branch: &str, remote: &str, head: &str) -> Result<(), OpError> {
    let remote_key = format!("branch.{branch}.remote");
    let merge_key = format!("branch.{branch}.merge");

    git(folder, &["config", &remote_key, remote]).await?;
    git(
        folder,
        &["config", &merge_key, &format!("refs/heads/{head}")],
    )
    .await?;

    Ok(())
}
