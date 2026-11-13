use std::path::{Path, PathBuf};

use markhor_contract::project::{CloneProject, ProjectFacts, ProjectReply};

use crate::op_error::OpError;
use crate::project::clone_claim::{CloneKey, claim_clone};
use crate::project::clone_run::clone_with_progress;
use crate::project::create::{ProjectContext, discard, make_folder, new_folder_facts};
use crate::project::input::{chosen_harness, clone_url, folder_name, name_from_url};
use crate::project::paths::path_text;
use crate::project::record::{earlier_reply, record_new};
use crate::store::handle::Store;

/* no row unless the clone finished */
pub async fn clone_project(
    ctx: &ProjectContext<'_>,
    body: CloneProject,
) -> Result<ProjectReply, OpError> {
    clone_url(&body.url)?;

    let name = match &body.name {
        Some(name) => folder_name(name)?,
        None => name_from_url(&body.url)?,
    };
    let harness = chosen_harness(ctx.adapters, body.default_harness)?;
    let parent = clone_parent(ctx, body.parent_path.as_deref())?;
    let (path, facts) = new_folder_facts(&parent, body.project_id, &name, harness)?;

    let key = CloneKey {
        url: body.url.clone(),
        path: path.clone(),
    };
    let turn = claim_clone(facts.project_id, key).await?;
    let store = ctx.store.clone();
    /* a dropped request must not kill git */
    let run = tokio::spawn(async move {
        let _turn = turn;

        clone_once(&store, facts, &path, &body.url).await
    });

    run.await
        .map_err(|error| OpError::Persistence(format!("clone task: {error}")))?
}

async fn clone_once(
    store: &Store,
    facts: ProjectFacts,
    path: &Path,
    url: &str,
) -> Result<ProjectReply, OpError> {
    if let Some(reply) = earlier_reply(store, facts.clone()).await? {
        return Ok(reply);
    }

    make_folder(path)?;

    let target = path_text(path)?;
    let cloned = clone_with_progress(
        store,
        facts.project_id,
        path,
        &["clone", "--progress", "--", url, &target],
    )
    .await;

    if let Err(error) = cloned {
        discard(path);

        return Err(error.into());
    }

    record_new(store, facts).await
}

/* same rules as opening a folder */
fn clone_parent(ctx: &ProjectContext<'_>, parent: Option<&str>) -> Result<PathBuf, OpError> {
    match parent {
        Some(text) => ctx.roots.folder(text),
        None => ctx.roots.ensure_projects_root(),
    }
}
