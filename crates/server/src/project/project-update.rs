use std::path::Path;

use markhor_contract::event::Event;
use markhor_contract::ids::ProjectId;
use markhor_contract::project::{ProjectReply, ReferenceDir, UpdateProject};

use crate::journal::append::{append_project, now};
use crate::op_error::OpError;
use crate::project::create::ProjectContext;
use crate::project::defaults::{apply, check_fit, checked_acp_default, touches_defaults};
use crate::project::input::{display_name, enabled_harness};
use crate::project::paths::{WorkspaceRoots, path_text};
use crate::project::record::project_reply;
use crate::project::row::{facts_of, live_project, update_project as store_update};

const MAX_REFERENCES: usize = 20;
const MAX_HINT_CHARS: usize = 200;

/* nothing changed: replayed, no event */
pub async fn update_project(
    ctx: &ProjectContext<'_>,
    project_id: ProjectId,
    body: UpdateProject,
) -> Result<ProjectReply, OpError> {
    let judged = touches_defaults(&body);

    if body.name.is_none() && !judged && body.references.is_none() {
        return Err(OpError::invalid("give at least one field to change"));
    }

    let name = body.name.as_deref().map(display_name).transpose()?;
    let harness = body
        .default_harness
        .map(|harness| enabled_harness(ctx.adapters, harness))
        .transpose()?;

    checked_acp_default(ctx.adapters, &body.default_acp_agent)?;
    let current = ctx
        .store
        .read(move |conn| live_project(conn, project_id))
        .await?;
    let references = body
        .references
        .map(|list| checked_references(ctx.roots, Path::new(&current.path), list))
        .transpose()?;
    let meta = ctx.store.meta();
    let (agent, account) = (body.default_acp_agent, body.default_account_id);

    ctx.store
        .write(move |tx| {
            let project = live_project(tx, project_id)?;
            let before = facts_of(&project);
            let mut after = before.clone();

            after.name = name.unwrap_or(after.name);
            after.default_harness = harness.unwrap_or(after.default_harness);
            after.references = references.unwrap_or(after.references);
            apply(&mut after, agent.clone(), account);

            if judged {
                check_fit(tx, &after)?;
            }

            if after == before {
                return Ok(project_reply(meta, true, project));
            }

            store_update(tx, &after)?;
            append_project(tx, meta, &now(tx)?, Event::ProjectUpdated(after))?;

            Ok(project_reply(meta, false, live_project(tx, project_id)?))
        })
        .await
}

/* existing folders under home, outside the project */
pub fn checked_references(
    roots: &WorkspaceRoots,
    project: &Path,
    list: Vec<ReferenceDir>,
) -> Result<Vec<ReferenceDir>, OpError> {
    if list.len() > MAX_REFERENCES {
        return Err(OpError::invalid("at most 20 reference folders"));
    }

    let mut checked: Vec<ReferenceDir> = Vec::with_capacity(list.len());

    for reference in list {
        let path = roots.folder(&reference.path)?;

        if path.starts_with(project) {
            return Err(OpError::invalid(
                "a reference must be outside the project folder",
            ));
        }

        let path = path_text(&path)?;

        if checked.iter().any(|seen| seen.path == path) {
            return Err(OpError::invalid("each reference folder once"));
        }

        checked.push(ReferenceDir {
            path,
            hint: checked_hint(reference.hint)?,
        });
    }

    Ok(checked)
}

fn checked_hint(hint: Option<String>) -> Result<Option<String>, OpError> {
    let Some(hint) = hint else {
        return Ok(None);
    };
    let hint = hint.trim();

    if hint.chars().count() > MAX_HINT_CHARS || hint.chars().any(char::is_control) {
        return Err(OpError::invalid(
            "a hint is one line of at most 200 characters",
        ));
    }

    Ok((!hint.is_empty()).then(|| hint.to_owned()))
}
