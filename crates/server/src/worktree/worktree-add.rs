use std::io::Write;
use std::path::{Path, PathBuf};

use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;

use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::git::repo::{commit_of, common_dir, current_branch, git, require_repo};
use crate::op_error::OpError;
use crate::project::paths::{WORKTREES_DIR, path_text};

const EXCLUDE_LINE: &str = ".zenro-worktrees/";

#[derive(Clone)]
pub struct AddedWorktree {
    pub folder: String,
    pub branch: String,
    pub base_branch: String,
    pub base_commit: String,
    /* false: an earlier attempt made the folder and this call only reused it */
    pub created: bool,
}

pub fn branch_for(conversation_id: ConversationId) -> String {
    let hex = conversation_id.0.simple().to_string();

    format!("zenro/{}", &hex[hex.len() - 12..])
}

pub fn folder_for(project: &Path, conversation_id: ConversationId) -> PathBuf {
    project
        .join(WORKTREES_DIR)
        .join(conversation_id.to_string())
}

pub async fn base_of(project: &Path) -> Result<(String, String), OpError> {
    require_repo(project).await?;

    let Some(base_branch) = current_branch(project).await? else {
        return Err(OpError::invalid(
            "the project has a detached HEAD; check out a branch first",
        ));
    };
    let base_commit = commit_of(project, "HEAD").await?;

    Ok((base_branch, base_commit))
}

/* git first; a crash leaves an untracked folder */
pub async fn add_worktree(
    project: &Path,
    conversation_id: ConversationId,
) -> Result<AddedWorktree, OpError> {
    let (base_branch, mut base_commit) = base_of(project).await?;
    let branch = branch_for(conversation_id);
    let folder = folder_for(project, conversation_id);

    exclude_worktrees(project).await?;

    let created = !folder.exists();

    if !created {
        if !adoptable(&folder, &branch).await {
            return Err(OpError::rejected(
                ErrorCode::GitFailed,
                "the worktree folder exists and is not this chat's branch",
            ));
        }

        base_commit = git(project, &["merge-base", &base_branch, &branch]).await?;
    } else {
        let target = path_text(&folder)?;

        run_ok(
            Tool::Git,
            project,
            &["worktree", "add", "-b", &branch, &target, "HEAD"],
            PUBLISH_STEP,
        )
        .await?;
    }

    let folder = std::fs::canonicalize(&folder)
        .map_err(|error| OpError::Persistence(format!("worktree folder: {error}")))?;

    Ok(AddedWorktree {
        folder: path_text(&folder)?,
        branch,
        base_branch,
        base_commit,
        created,
    })
}

/* a retry after a crash reuses its folder */
async fn adoptable(folder: &Path, branch: &str) -> bool {
    folder.join(".git").is_file()
        && matches!(current_branch(folder).await, Ok(Some(found)) if found == branch)
}

/* info/exclude, never the project's .gitignore */
pub async fn exclude_worktrees(project: &Path) -> Result<(), OpError> {
    let info = common_dir(project).await?.join("info");
    let exclude = info.join("exclude");
    let current = std::fs::read_to_string(&exclude).unwrap_or_default();

    if current.lines().any(|line| line.trim() == EXCLUDE_LINE) {
        return Ok(());
    }

    let written = std::fs::create_dir_all(&info).and_then(|()| {
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&exclude)?;
        let gap = if current.is_empty() || current.ends_with('\n') {
            ""
        } else {
            "\n"
        };

        writeln!(file, "{gap}{EXCLUDE_LINE}")
    });

    written.map_err(|error| OpError::Persistence(format!("cannot update info/exclude: {error}")))
}
