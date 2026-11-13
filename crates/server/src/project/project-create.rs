use std::path::{Path, PathBuf};

use markhor_contract::harness::Harness;
use markhor_contract::ids::ProjectId;
use markhor_contract::project::{CreateProject, OpenProject, ProjectFacts, ProjectReply};
use markhor_contract::reply::ErrorCode;

use crate::adapter_select::Adapters;
use crate::git::command::{PUBLISH_STEP, Tool, run_ok};
use crate::op_error::OpError;
use crate::project::clone_slots::CloneSlots;
use crate::project::input::{chosen_harness, display_name, folder_name};
use crate::project::paths::{WorkspaceRoots, path_text};
use crate::project::record::{earlier_reply, record_new};
use crate::store::handle::Store;

pub struct ProjectContext<'a> {
    pub store: &'a Store,
    pub roots: &'a WorkspaceRoots,
    pub adapters: &'a Adapters,
    pub clones: &'a CloneSlots,
}

/* git init plus an empty first commit */
pub async fn create_project(
    ctx: &ProjectContext<'_>,
    body: CreateProject,
) -> Result<ProjectReply, OpError> {
    let name = folder_name(&body.name)?;
    let harness = chosen_harness(ctx.adapters, body.default_harness)?;
    let parent = ctx.roots.ensure_projects_root()?;
    let (path, facts) = new_folder_facts(&parent, body.project_id, &name, harness)?;

    if let Some(reply) = earlier_reply(ctx.store, facts.clone(), None).await? {
        return Ok(reply);
    }

    make_folder(&path)?;

    let made = async {
        run_ok(Tool::Git, &path, &["init"], PUBLISH_STEP).await?;
        run_ok(
            Tool::Git,
            &path,
            &["commit", "--allow-empty", "-m", "Initial commit"],
            PUBLISH_STEP,
        )
        .await
    };

    if let Err(error) = made.await {
        discard(&path).await;

        return Err(error.into());
    }

    record_new(ctx.store, facts, None).await
}

/* an existing folder under home; git optional */
pub async fn open_project(
    ctx: &ProjectContext<'_>,
    body: OpenProject,
) -> Result<ProjectReply, OpError> {
    let path = ctx.roots.folder(&body.path)?;
    let name = match &body.name {
        Some(name) => display_name(name)?,
        None => display_name(&base_name(&path))?,
    };
    let facts = ProjectFacts {
        project_id: body.project_id,
        name,
        path: path_text(&path)?,
        default_harness: chosen_harness(ctx.adapters, body.default_harness)?,
        default_acp_agent: None,
        default_account_id: None,
        references: Vec::new(),
    };

    record_new(ctx.store, facts, None).await
}

pub fn new_folder_facts(
    parent: &Path,
    project_id: ProjectId,
    name: &str,
    harness: Harness,
) -> Result<(PathBuf, ProjectFacts), OpError> {
    let path = parent.join(name);
    let facts = ProjectFacts {
        project_id,
        name: name.to_owned(),
        path: path_text(&path)?,
        default_harness: harness,
        default_acp_agent: None,
        default_account_id: None,
        references: Vec::new(),
    };

    Ok((path, facts))
}

/* atomic: whoever creates it owns it */
pub fn make_folder(path: &Path) -> Result<(), OpError> {
    std::fs::create_dir(path).map_err(|error| {
        if error.kind() == std::io::ErrorKind::AlreadyExists {
            return OpError::rejected(
                ErrorCode::PathExists,
                "something already exists at that path",
            );
        }

        OpError::Persistence(format!("cannot create the project folder: {error}"))
    })
}

/* only folders this request created; off async workers */
pub async fn discard(path: &Path) {
    let owned = path.to_owned();
    let removed = tokio::task::spawn_blocking(move || std::fs::remove_dir_all(owned)).await;
    let error = match removed {
        Ok(Ok(())) => return,
        Ok(Err(error)) => error.to_string(),
        Err(error) => error.to_string(),
    };

    tracing::warn!(path = %path.display(), %error, "could not remove a half-made project folder");
}

fn base_name(path: &Path) -> String {
    path.file_name()
        .map(|name| name.to_string_lossy().into_owned())
        .unwrap_or_else(|| path.to_string_lossy().into_owned())
}
