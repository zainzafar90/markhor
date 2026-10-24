use rusqlite::Connection;
use zenro_contract::event::Event;
use zenro_contract::project::{Project, ProjectFacts, ProjectReply};
use zenro_contract::reply::ErrorCode;

use crate::journal::append::{append_project, now};
use crate::op_error::OpError;
use crate::project::row::{find_project, hydrate_new, insert_project};
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

/* before touching disk: a replay or a conflict ends here */
pub async fn earlier_reply(
    store: &Store,
    facts: ProjectFacts,
) -> Result<Option<ProjectReply>, OpError> {
    let meta = store.meta();

    store.read(move |conn| replay_of(conn, meta, &facts)).await
}

pub async fn record_new(store: &Store, facts: ProjectFacts) -> Result<ProjectReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            if let Some(reply) = replay_of(tx, meta, &facts)? {
                return Ok(reply);
            }

            let at = now(tx)?;

            insert_project(tx, &facts, &at)?;
            append_project(tx, meta, &at, Event::ProjectCreated(facts.clone()))?;

            Ok(project_reply(meta, false, hydrate_new(facts, at)))
        })
        .await
}

fn replay_of(
    conn: &Connection,
    meta: EnvironmentMeta,
    facts: &ProjectFacts,
) -> Result<Option<ProjectReply>, OpError> {
    let Some(stored) = find_project(conn, facts.project_id)? else {
        return Ok(None);
    };
    let project = stored.project;
    let same = project.name == facts.name
        && project.path == facts.path
        && project.default_harness == facts.default_harness;

    if !same {
        return Err(OpError::rejected(
            ErrorCode::ProjectIdConflict,
            "project_id was already used with a different body",
        ));
    }

    Ok(Some(project_reply(meta, true, project)))
}

pub fn project_reply(meta: EnvironmentMeta, replayed: bool, project: Project) -> ProjectReply {
    ProjectReply {
        environment_id: meta.environment_id,
        replayed,
        project,
    }
}
