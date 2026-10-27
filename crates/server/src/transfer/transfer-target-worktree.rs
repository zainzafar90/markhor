use std::path::Path;

use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;
use zenro_contract::transfer_steps::FolderFacts;

use crate::git::command::{PUBLISH_STEP, Tool, run, run_ok};
use crate::git::repo::{branch_exists, current_branch};
use crate::op_error::OpError;
use crate::project::paths::path_text;
use crate::transfer::patch_check::check_patch;
use crate::transfer::target_plan::Matched;
use crate::worktree::add::{branch_for, exclude_worktrees, folder_for};

pub struct Made {
    pub path: String,
    pub branch: String,
}

/* the chat's own branch name when it is free here, else a zenro one */
async fn local_branch(
    project: &Path,
    chat: ConversationId,
    wanted: &str,
) -> Result<String, OpError> {
    match branch_exists(project, wanted).await? {
        true => Ok(branch_for(chat)),
        false => Ok(wanted.to_owned()),
    }
}

/* a retry after a crash reuses the folder its first try made */
async fn adopted(folder: &Path, chat: ConversationId, wanted: &str) -> Option<String> {
    if !folder.join(".git").is_file() {
        return None;
    }

    let found = current_branch(folder).await.ok().flatten()?;

    (found == wanted || found == branch_for(chat)).then_some(found)
}

/* never the project's own checkout: a new worktree on the remote's commit */
pub async fn make_worktree(
    matched: &Matched,
    chat: ConversationId,
    folder: &FolderFacts,
) -> Result<Made, OpError> {
    let project = matched.path.as_path();
    let target = folder_for(project, chat);

    exclude_worktrees(project).await?;

    let branch = match adopted(&target, chat, &folder.branch).await {
        Some(found) => found,
        None => {
            let local = local_branch(project, chat, &folder.branch).await?;
            let start = format!("refs/remotes/{}/{}", matched.remote, folder.branch);
            let text = path_text(&target)?;

            run_ok(
                Tool::Git,
                project,
                &["worktree", "add", "-b", &local, &text, &start],
                PUBLISH_STEP,
            )
            .await?;

            local
        }
    };
    let path = std::fs::canonicalize(&target)
        .map_err(|error| OpError::Persistence(format!("worktree folder: {error}")))?;

    Ok(Made {
        path: path_text(&path)?,
        branch,
    })
}

/* all or nothing: git applies every file or none */
pub async fn apply_patch(worktree: &Path, patch: &Path) -> Result<(), OpError> {
    check_patch(worktree, patch).await?;

    let patch = path_text(patch)?;
    let done = run(
        Tool::Git,
        worktree,
        &["apply", "--binary", "--whitespace=nowarn", &patch],
        PUBLISH_STEP,
    )
    .await?;

    match done.success {
        true => Ok(()),
        false => Err(OpError::rejected(
            ErrorCode::MoveRefused,
            format!(
                "The uncommitted changes do not apply there: {}",
                done.stderr
            ),
        )),
    }
}

/* a failed move leaves no worktree and no branch behind */
pub async fn drop_worktree(project: &Path, path: &str, branch: &str) -> Result<(), OpError> {
    if Path::new(path).exists() {
        run_ok(
            Tool::Git,
            project,
            &["worktree", "remove", "--force", path],
            PUBLISH_STEP,
        )
        .await?;
    }

    run_ok(Tool::Git, project, &["worktree", "prune"], PUBLISH_STEP).await?;

    if branch_exists(project, branch).await? {
        run_ok(Tool::Git, project, &["branch", "-D", branch], PUBLISH_STEP).await?;
    }

    Ok(())
}
