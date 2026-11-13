use markhor_contract::event::Event;
use markhor_contract::project::{Project, ProjectFacts, ProjectReply};
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, params};

use crate::journal::append::{append_project, now};
use crate::op_error::OpError;
use crate::project::row::{find_project, hydrate_new, insert_project};
use crate::store::handle::Store;
use crate::store::open::EnvironmentMeta;

pub async fn earlier_reply(
    store: &Store,
    facts: ProjectFacts,
    clone_url: Option<String>,
) -> Result<Option<ProjectReply>, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| replay_of(conn, meta, &facts, clone_url.as_deref()))
        .await
}

pub async fn record_new(
    store: &Store,
    facts: ProjectFacts,
    clone_url: Option<String>,
) -> Result<ProjectReply, OpError> {
    let meta = store.meta();

    store
        .write(move |tx| {
            if let Some(reply) = replay_of(tx, meta, &facts, clone_url.as_deref())? {
                return Ok(reply);
            }

            let at = now(tx)?;

            insert_project(tx, &facts, &at)?;
            tx.execute(
                "UPDATE projects SET clone_url = ?2 WHERE project_id = ?1",
                params![facts.project_id.to_string(), clone_url],
            )?;
            append_project(tx, meta, &at, Event::ProjectCreated(facts.clone()))?;

            Ok(project_reply(meta, false, hydrate_new(facts, at)))
        })
        .await
}

fn replay_of(
    conn: &Connection,
    meta: EnvironmentMeta,
    facts: &ProjectFacts,
    clone_url: Option<&str>,
) -> Result<Option<ProjectReply>, OpError> {
    let Some(stored) = find_project(conn, facts.project_id)? else {
        return Ok(None);
    };
    let stored_url: Option<String> = conn.query_row(
        "SELECT clone_url FROM projects WHERE project_id = ?1",
        params![facts.project_id.to_string()],
        |row| row.get(0),
    )?;
    let project = stored.project;
    let same = project.name == facts.name
        && project.path == facts.path
        && project.default_harness == facts.default_harness
        && stored_url.as_deref() == clone_url;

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
