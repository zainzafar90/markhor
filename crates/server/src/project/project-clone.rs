use std::path::{Path, PathBuf};

use markhor_contract::project::{CloneProject, ProjectFacts, ProjectReply};

use crate::op_error::OpError;
use crate::project::clone_auth::clone_refusal;
use crate::project::clone_claim::{CloneClaim, CloneKey, claim_clone};
use crate::project::clone_run::clone_with_progress;
use crate::project::clone_slots::CloneSlot;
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
    let url = clone_url(&body.url)?;

    let name = match &body.name {
        Some(name) => folder_name(name)?,
        None => name_from_url(&url)?,
    };
    let harness = chosen_harness(ctx.adapters, body.default_harness)?;
    let parent = clone_parent(ctx, body.parent_path.as_deref())?;
    let (path, facts) = new_folder_facts(&parent, body.project_id, &name, harness)?;

    let key = CloneKey {
        url: url.clone(),
        path: path.clone(),
    };
    let mut turn = claim_clone(facts.project_id, key).await?;

    if let Some(reply) = earlier_reply(ctx.store, facts.clone(), Some(url.clone())).await? {
        return Ok(reply);
    }

    let mut slot = ctx.clones.admit()?;
    let store = ctx.store.clone();
    /* a dropped request must not kill git */
    let run =
        tokio::spawn(
            async move { clone_once(&store, facts, &path, &url, &mut slot, &mut turn).await },
        );

    run.await
        .map_err(|error| OpError::Persistence(format!("clone task: {error}")))?
}

/* a failed or stopped clone leaves no folder */
async fn clone_once(
    store: &Store,
    facts: ProjectFacts,
    path: &Path,
    url: &str,
    slot: &mut CloneSlot,
    turn: &mut CloneClaim,
) -> Result<ProjectReply, OpError> {
    let target = path_text(path)?;

    make_folder(path)?;

    let args = ["clone", "--progress", "--", url, &target];
    let cloned = tokio::select! {
        biased;
        stopped = slot.stopped() => Err(stopped),
        cancelled = turn.cancelled() => Err(cancelled),
        done = clone_with_progress(store, facts.project_id, path, &args) => done.map_err(clone_refusal),
    };

    if let Err(error) = cloned {
        discard(path).await;

        return Err(error);
    }

    record_new(store, facts, Some(url.to_owned())).await
}

/* same rules as opening a folder */
fn clone_parent(ctx: &ProjectContext<'_>, parent: Option<&str>) -> Result<PathBuf, OpError> {
    match parent {
        Some(text) => ctx.roots.folder(text),
        None => ctx.roots.ensure_projects_root(),
    }
}

#[cfg(test)]
#[path = "project-clone-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "project-clone-cancel-tests.rs"]
mod cancel_tests;
