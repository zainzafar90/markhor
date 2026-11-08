use crate::git::command::{PUBLISH_STEP, Tool};
use crate::git::repo::{branch_exists, common_dir};
use crate::op_error::OpError;
use crate::project::paths::path_text;
use crate::worktree::add::AddRequest;
use crate::worktree::base::ResolvedBase;
use crate::worktree::branch_name::{branch_name, with_suffix};
use crate::worktree::failed_add::discard_failed_add;
use markhor_contract::reply::ErrorCode;

const MAX_BRANCH_TRIES: u32 = 20;

/* suffix collisions, including concurrent branch creation */
pub async fn create(
    request: &AddRequest<'_>,
    base: &ResolvedBase,
    folder: &crate::worktree::root_pin::PinnedWorktree,
    requested_branch: Option<&str>,
) -> Result<String, OpError> {
    let first = requested_branch.map(str::to_owned).unwrap_or_else(|| {
        branch_name(
            request.config.prefix(),
            request.title,
            request.conversation_id,
        )
    });
    let attempts = if requested_branch.is_some() {
        1
    } else {
        MAX_BRANCH_TRIES
    };
    let git_dir = path_text(&common_dir(request.project).await?)?;
    let project_path = path_text(request.project)?;

    for attempt in 1..=attempts {
        let branch = with_suffix(&first, attempt);

        if branch_exists(request.project, &branch).await? {
            continue;
        }

        let args = [
            "--git-dir",
            &git_dir,
            "--work-tree",
            &project_path,
            "worktree",
            "add",
            "-b",
            &branch,
            &folder.name,
            &base.commit,
        ];
        let mut command = crate::git::command::command(Tool::Git, request.project, &args);

        folder
            .parent
            .bind_command(&mut command)
            .map_err(|error| OpError::invalid(format!("cannot bind worktree root: {error}")))?;

        let output =
            crate::git::command::run_command(Tool::Git, command, "git worktree add", PUBLISH_STEP)
                .await?;

        if output.status.success() {
            return Ok(branch);
        }

        let failure = OpError::rejected(
            ErrorCode::GitFailed,
            format!(
                "git worktree add failed: {}",
                String::from_utf8_lossy(&output.stderr).trim()
            ),
        );

        if !branch_exists(request.project, &branch).await? {
            return Err(failure);
        }

        if discard_failed_add(request.project, &branch, &folder.name).await? {
            return Err(failure);
        }
    }

    if requested_branch.is_some() {
        return Err(OpError::invalid(format!(
            "branch {first} already exists; choose another name"
        )));
    }

    Err(OpError::rejected(
        ErrorCode::GitFailed,
        "could not find a free branch name",
    ))
}
