use std::io::Write;
use std::path::{Path, PathBuf};

use zenro_contract::ids::{ConversationId, ProjectId};
use zenro_contract::reply::ErrorCode;
use zenro_contract::worktree_base::BaseFetch;

use crate::git::command::{PUBLISH_STEP, Tool, run};
use crate::git::repo::{branch_exists, common_dir, current_branch, git};
use crate::op_error::OpError;
use crate::project::paths::{WORKTREES_DIR, path_text};
use crate::worktree::base::{ResolvedBase, resolve_base};
use crate::worktree::branch_name::{branch_name, short_id, with_suffix};
use crate::worktree::config::WorktreeConfig;
use crate::worktree::env_copy::{CopyReport, copy_env_files};
use crate::worktree::root::folder_for as root_folder;

const EXCLUDE_LINE: &str = ".zenro-worktrees/";
const MAX_BRANCH_TRIES: u32 = 20;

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

/* an in-folder chat's PR branch */
pub fn branch_for(conversation_id: ConversationId) -> String {
    format!("zenro/{}", short_id(conversation_id))
}

pub fn folder_for(project: &Path, conversation_id: ConversationId) -> PathBuf {
    project
        .join(WORKTREES_DIR)
        .join(conversation_id.to_string())
}

/* git first; a crash leaves an untracked folder */
pub async fn add_worktree(request: AddRequest<'_>) -> Result<AddedWorktree, OpError> {
    let project = request.project;
    let base = resolve_base(project, request.base).await?;
    let folder = root_folder(
        project,
        request.project_id,
        request.conversation_id,
        request.config,
    )?;

    exclude_worktrees(project).await?;

    let created = !folder.exists();
    let (branch, base_commit) = match created {
        true => (create(&request, &base, &folder).await?, base.commit.clone()),
        false => adopt(project, &folder, &base).await?,
    };
    let folder = std::fs::canonicalize(&folder)
        .map_err(|error| OpError::Persistence(format!("worktree folder: {error}")))?;
    let copy = created.then(|| copy_env_files(project, &folder, request.copy_paths));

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

/* a taken name gets -2, -3; losing a race moves on the same way */
async fn create(
    request: &AddRequest<'_>,
    base: &ResolvedBase,
    folder: &Path,
) -> Result<String, OpError> {
    let first = branch_name(
        request.config.prefix(),
        request.title,
        request.conversation_id,
    );
    let target = path_text(folder)?;

    for attempt in 1..=MAX_BRANCH_TRIES {
        let branch = with_suffix(&first, attempt);

        if branch_exists(request.project, &branch).await? {
            continue;
        }

        let args = ["worktree", "add", "-b", &branch, &target, &base.commit];
        let output = run(Tool::Git, request.project, &args, PUBLISH_STEP).await?;

        if output.success {
            return Ok(branch);
        }

        if !branch_exists(request.project, &branch).await? {
            return Err(OpError::rejected(
                ErrorCode::GitFailed,
                format!("git worktree add failed: {}", output.stderr.trim()),
            ));
        }
    }

    Err(OpError::rejected(
        ErrorCode::GitFailed,
        "could not find a free branch name",
    ))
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
