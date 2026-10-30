use markhor_contract::agent_mcp::TurnSpawn;
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId, RunId};
use rusqlite::{Connection, OptionalExtension};

use crate::command::receipt::parse_uuid;
use crate::mcp::sessions::{McpScope, McpSessions};
use crate::op_error::OpError;
use crate::store::handle::Store;

/* OpenCode shares one server; no per-chat token */
pub fn harness_takes_tools(harness: Harness) -> bool {
    matches!(harness, Harness::Claude | Harness::Codex | Harness::Fake)
}

fn conversation_project(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Option<ProjectId>, OpError> {
    let project: Option<Option<String>> = conn
        .query_row(
            "SELECT project_id FROM conversations WHERE conversation_id = ?1",
            [conversation_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    project
        .flatten()
        .map(|id| parse_uuid(&id).map(ProjectId))
        .transpose()
}

fn tools_on(conn: &Connection, project: ProjectId) -> Result<bool, OpError> {
    let enabled: Option<bool> = conn
        .query_row(
            "SELECT enabled FROM project_agent_tools WHERE project_id = ?1",
            [project.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    Ok(enabled.unwrap_or(false))
}

/* a call that was let in must still be allowed when its effect commits or its result leaves */
pub fn require_tools_on(
    conn: &Connection,
    sessions: &McpSessions,
    scope: McpScope,
) -> Result<(), OpError> {
    let live: bool = conn.query_row(
        "SELECT archived_at IS NULL FROM conversations WHERE conversation_id = ?1",
        [scope.conversation_id.to_string()],
        |row| row.get(0),
    )?;

    match live && sessions.is_current(scope) && tools_on(conn, scope.project_id)? {
        true => Ok(()),
        false => Err(OpError::invalid(
            "agent tools were turned off or this chat was archived",
        )),
    }
}

pub async fn turn_spawn(
    sessions: &McpSessions,
    store: &Store,
    conversation_id: ConversationId,
    run_id: RunId,
    harness: Harness,
) -> Result<TurnSpawn, OpError> {
    let origin = Some(conversation_id.to_string());

    if !harness_takes_tools(harness) {
        return Ok(TurnSpawn {
            origin,
            mcp: None,
            ..TurnSpawn::default()
        });
    }

    /* the generation is read before the setting: a switch-off after it stops the mint */
    let reader = sessions.clone();
    let project = store
        .read(move |conn| {
            let Some(project) = conversation_project(conn, conversation_id)? else {
                return Ok(None);
            };
            let seen = reader.generation(project);

            Ok(tools_on(conn, project)?.then_some((project, seen)))
        })
        .await?;
    let Some((project_id, seen)) = project else {
        return Ok(TurnSpawn {
            origin,
            mcp: None,
            ..TurnSpawn::default()
        });
    };
    let scope = McpScope {
        conversation_id,
        run_id,
        project_id,
        generation: seen,
    };
    let mcp = sessions.mint(scope, seen).map_err(OpError::Persistence)?;

    Ok(TurnSpawn {
        origin,
        mcp,
        ..TurnSpawn::default()
    })
}
