use std::io::Write;
use std::path::{Path, PathBuf};

use markhor_contract::ids::{ConversationId, ProjectId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::worktree_base::BaseFetch;

use crate::git::repo::{common_dir, current_branch, git};
use crate::op_error::OpError;
use crate::project::paths::{WORKTREES_DIR, path_text};
use crate::worktree::base::{ResolvedBase, resolve_base};
use crate::worktree::branch_name::{require_ref, short_id};
use crate::worktree::config::WorktreeConfig;
use crate::worktree::env_copy::CopyReport;
use crate::worktree::root::folder_for as root_folder;

const EXCLUDE_LINE: &str = ".markhor-worktrees/";

#[derive(Clone)]
pub struct AddedWorktree {
    pub folder: String,
    pub branch: String,
    pub base_branch: String,
    pub base_commit: String,
    /* false: an earlier attempt made the folder and this call only reused it */
    pub created: bool,
    pub fetch: Option<BaseFetch>,
    pub copy: Option<CopyReport>,
}

pub struct AddRequest<'a> {
    pub project: &'a Path,
    pub project_id: ProjectId,
    pub conversation_id: ConversationId,
    pub title: Option<&'a str>,
    pub base: Option<&'a str>,
    pub config: &'a WorktreeConfig,
    pub copy_paths: &'a [String],
}

/* an in-folder chat's pr branch */
pub fn branch_for(conversation_id: ConversationId) -> String {
    format!("markhor/{}", short_id(conversation_id))
}

pub fn folder_for(project: &Path, conversation_id: ConversationId) -> PathBuf {
    project
        .join(WORKTREES_DIR)
        .join(conversation_id.to_string())
}

/* git first; a crash leaves an untracked folder */
pub async fn add_worktree(request: AddRequest<'_>) -> Result<AddedWorktree, OpError> {
    add_named_worktree(request, None).await
}

pub async fn add_named_worktree(
    request: AddRequest<'_>,
    requested_branch: Option<&str>,
) -> Result<AddedWorktree, OpError> {
    if let Some(branch) = requested_branch {
        require_ref(branch)?;
    }

    let project = request.project;
    let base = resolve_base(project, request.base).await?;
    let folder = root_folder(
        project,
        request.project_id,
        request.conversation_id,
        request.config,
    )?;

    exclude_worktrees(project).await?;

    let created = !folder.path()?.exists();
    let (branch, base_commit) = match created {
        true => (
            crate::worktree::create::create(&request, &base, &folder, requested_branch).await?,
            base.commit.clone(),
        ),
        false => adopt(project, &folder.path()?, &base).await?,
    };

    if requested_branch.is_some_and(|requested| requested != branch) {
        return Err(OpError::invalid(
            "the existing worktree has a different branch",
        ));
    }

    let target = folder.folder()?;
    let folder = target
        .current_path()
        .map_err(|error| OpError::Persistence(format!("worktree folder: {error}")))?;
    let copy = created.then(|| {
        crate::worktree::env_copy::copy_env_to_pinned(project, &target, request.copy_paths)
    });

    Ok(AddedWorktree {
        folder: path_text(&folder)?,
        branch,
        base_branch: base.name,
        base_commit,
        created,
        fetch: base.fetch,
        copy,
    })
}

/* a retry after a crash reuses its folder */
async fn adopt(
    project: &Path,
    folder: &Path,
    base: &ResolvedBase,
) -> Result<(String, String), OpError> {
    let found = match folder.join(".git").is_file() {
        true => current_branch(folder).await.ok().flatten(),
        false => None,
    };
    let Some(branch) = found else {
        return Err(OpError::rejected(
            ErrorCode::GitFailed,
            "the worktree folder exists and is not a worktree",
        ));
    };

    let commit = git(project, &["merge-base", &base.name, &branch]).await?;

    Ok((branch, commit))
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

#[cfg(test)]
#[path = "worktree-named-create-tests.rs"]
mod named_create_tests;
