use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::ids::ProjectId;
use markhor_contract::project::{Project, ProjectCreated, ProjectFacts, ReferenceDir};
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::command::receipt::parse_uuid;
use crate::handoff::key::AgentKey;
use crate::op_error::OpError;

pub const PROJECT_COLUMNS: &str =
    "project_id, name, path, default_harness, created_at, last_active_at, removed_at,
     default_acp_agent, default_account_id";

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
            acp_agent: row.get(7)?,
            account: row.get(8)?,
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
    acp_agent: Option<String>,
    account: Option<String>,
}

/* references read in the same connection */
pub fn hydrate(conn: &Connection, row: StoredRow) -> Result<Project, OpError> {
    let project_id = ProjectId(parse_uuid(&row.id)?);
    let agent = AgentKey::from_columns(&row.harness, row.acp_agent, row.account)?;

    Ok(Project {
        project_id,
        references: load_references(conn, project_id)?,
        name: row.name,
        path: row.path,
        default_harness: agent.harness,
        default_acp_agent: agent.acp_agent,
        default_account_id: agent.account,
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
        default_acp_agent: facts.default_acp_agent,
        default_account_id: facts.default_account_id,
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
        default_acp_agent: project.default_acp_agent.clone(),
        default_account_id: project.default_account_id,
        references: project.references.clone(),
    }
}

pub fn insert_project(
    conn: &Connection,
    created: &ProjectCreated,
    at: &str,
) -> Result<(), OpError> {
    let facts = &created.facts;
    let inserted = conn.execute(
        "INSERT INTO projects (project_id, name, path, default_harness, created_at, last_active_at,
             default_acp_agent, default_account_id, clone_url)
         VALUES (?1, ?2, ?3, ?4, ?5, ?5, ?6, ?7, ?8)
         ON CONFLICT DO NOTHING",
        params![
            facts.project_id.to_string(),
            facts.name,
            facts.path,
            facts.default_harness.as_str(),
            at,
            facts.default_acp_agent.as_ref().map(AcpAgentId::as_str),
            facts.default_account_id.map(|id| id.to_string()),
            created.clone_url,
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
        "UPDATE projects SET name = ?2, path = ?3, default_harness = ?4,
             default_acp_agent = ?5, default_account_id = ?6
         WHERE project_id = ?1",
        params![
            facts.project_id.to_string(),
            facts.name,
            facts.path,
            facts.default_harness.as_str(),
            facts.default_acp_agent.as_ref().map(AcpAgentId::as_str),
            facts.default_account_id.map(|id| id.to_string()),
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
