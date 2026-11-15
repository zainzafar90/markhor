use markhor_contract::agent_mcp::{McpAttach, TurnSpawn};
use markhor_contract::harness::Harness;
use markhor_contract::ids::{ConversationId, ProjectId, RunId};
use rusqlite::{Connection, OptionalExtension};

use crate::command::receipt::parse_uuid;
use crate::mcp::project_tools::{ToolGroup, read_project_tools};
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

/* admitted calls are rechecked at commit and result */
pub fn require_tools_on(
    conn: &Connection,
    sessions: &McpSessions,
    scope: McpScope,
    group: ToolGroup,
) -> Result<(), OpError> {
    let live: bool = conn.query_row(
        "SELECT archived_at IS NULL FROM conversations WHERE conversation_id = ?1",
        [scope.conversation_id.to_string()],
        |row| row.get(0),
    )?;

    let allowed = read_project_tools(conn, scope.project_id)?.allows(group);

    /* after the tools read; flips revoke before commit */
    match live && allowed && sessions.is_current(scope) {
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

    /* read generation before setting: later switch-off blocks mint */
    let reader = sessions.clone();
    let project = store
        .read(move |conn| {
            let Some(project) = conversation_project(conn, conversation_id)? else {
                return Ok(None);
            };
            let seen = reader.generation(project);

            let tools = read_project_tools(conn, project)?;

            Ok(tools.any().then_some((project, seen, tools.own_mcp)))
        })
        .await?;
    let Some((project_id, seen, own_mcp)) = project else {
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
        session: 0,
    };
    let mcp = sessions
        .mint(scope, seen)
        .map_err(OpError::Persistence)?
        .map(|attach| McpAttach { own_mcp, ..attach });

    Ok(TurnSpawn {
        origin,
        mcp,
        ..TurnSpawn::default()
    })
}
