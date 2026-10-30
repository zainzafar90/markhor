use markhor_contract::ids::ProjectId;
use markhor_contract::project::{Project, ProjectFacts, ReferenceDir};
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::command::receipt::{parse_harness, parse_uuid};
use crate::op_error::OpError;

pub const PROJECT_COLUMNS: &str =
    "project_id, name, path, default_harness, created_at, last_active_at, removed_at";

pub struct StoredProject {
    pub project: Project,
    pub removed: bool,
}

pub fn project_from_row(row: &Row<'_>) -> rusqlite::Result<(StoredRow, Option<String>)> {
    Ok((
        StoredRow {
            id: row.get(0)?,
            name: row.get(1)?,
            path: row.get(2)?,
            harness: row.get(3)?,
            created_at: row.get(4)?,
            last_active_at: row.get(5)?,
        },
        row.get(6)?,
    ))
}

pub struct StoredRow {
    id: String,
    name: String,
    path: String,
    harness: String,
    created_at: String,
    last_active_at: String,
}

/* references read in the same connection */
pub fn hydrate(conn: &Connection, row: StoredRow) -> Result<Project, OpError> {
    let project_id = ProjectId(parse_uuid(&row.id)?);

    Ok(Project {
        project_id,
        references: load_references(conn, project_id)?,
        name: row.name,
        path: row.path,
        default_harness: parse_harness(&row.harness)?,
        created_at: row.created_at,
        last_active_at: row.last_active_at,
    })
}

pub fn find_project(conn: &Connection, id: ProjectId) -> Result<Option<StoredProject>, OpError> {
    let sql = format!("SELECT {PROJECT_COLUMNS} FROM projects WHERE project_id = ?1");
    let row = conn
        .query_row(&sql, params![id.to_string()], project_from_row)
        .optional()?;
    let Some((row, removed_at)) = row else {
        return Ok(None);
    };

    Ok(Some(StoredProject {
        project: hydrate(conn, row)?,
        removed: removed_at.is_some(),
    }))
}

pub fn live_project(conn: &Connection, id: ProjectId) -> Result<Project, OpError> {
    match find_project(conn, id)? {
        Some(stored) if !stored.removed => Ok(stored.project),
        _ => Err(OpError::not_found("project not found")),
    }
}

pub fn hydrate_new(facts: ProjectFacts, at: String) -> Project {
    Project {
        project_id: facts.project_id,
        name: facts.name,
        path: facts.path,
        default_harness: facts.default_harness,
        references: facts.references,
        created_at: at.clone(),
        last_active_at: at,
    }
}

pub fn facts_of(project: &Project) -> ProjectFacts {
    ProjectFacts {
        project_id: project.project_id,
        name: project.name.clone(),
        path: project.path.clone(),
        default_harness: project.default_harness,
        references: project.references.clone(),
    }
}

pub fn insert_project(conn: &Connection, facts: &ProjectFacts, at: &str) -> Result<(), OpError> {
    let inserted = conn.execute(
        "INSERT INTO projects (project_id, name, path, default_harness, created_at, last_active_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5)
         ON CONFLICT DO NOTHING",
        params![
            facts.project_id.to_string(),
            facts.name,
            facts.path,
            facts.default_harness.as_str(),
            at,
        ],
    )?;

    if inserted != 1 {
        return Err(OpError::rejected(
            ErrorCode::ProjectExists,
            "a live project already uses that folder",
        ));
    }

    replace_references(conn, facts.project_id, &facts.references)
}

pub fn update_project(conn: &Connection, facts: &ProjectFacts) -> Result<(), OpError> {
    conn.execute(
        "UPDATE projects SET name = ?2, path = ?3, default_harness = ?4 WHERE project_id = ?1",
        params![
            facts.project_id.to_string(),
            facts.name,
            facts.path,
            facts.default_harness.as_str(),
        ],
    )?;

    replace_references(conn, facts.project_id, &facts.references)
}

pub fn load_references(conn: &Connection, id: ProjectId) -> Result<Vec<ReferenceDir>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT path, hint FROM project_references WHERE project_id = ?1 ORDER BY position",
    )?;
    let rows = statement.query_map(params![id.to_string()], |row| {
        Ok(ReferenceDir {
            path: row.get(0)?,
            hint: row.get(1)?,
        })
    })?;

    Ok(rows.collect::<Result<_, _>>()?)
}

pub fn replace_references(
    conn: &Connection,
    id: ProjectId,
    references: &[ReferenceDir],
) -> Result<(), OpError> {
    conn.execute(
        "DELETE FROM project_references WHERE project_id = ?1",
        params![id.to_string()],
    )?;

    for (position, reference) in references.iter().enumerate() {
        conn.execute(
            "INSERT INTO project_references (project_id, position, path, hint)
             VALUES (?1, ?2, ?3, ?4)",
            params![id.to_string(), position, reference.path, reference.hint],
        )?;
    }

    Ok(())
}
