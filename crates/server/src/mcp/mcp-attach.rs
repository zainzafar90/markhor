use rusqlite::{Connection, OptionalExtension};
use zenro_contract::agent_mcp::TurnSpawn;
use zenro_contract::harness::Harness;
use zenro_contract::ids::{ConversationId, ProjectId, RunId};

use crate::command::receipt::parse_uuid;
use crate::mcp::sessions::{McpScope, McpSessions};
use crate::op_error::OpError;
use crate::process::marker::origin_marker;
use crate::store::handle::Store;

/* OpenCode shares one server across chats, so no token can name a chat; pi's bridge is unbuilt */
pub fn harness_takes_tools(harness: Harness) -> bool {
    matches!(harness, Harness::Claude | Harness::Codex | Harness::Fake)
}

/* the chat's project, when a person turned agent tools on for it */
pub fn tools_project(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Option<ProjectId>, OpError> {
    let project: Option<String> = conn
        .query_row(
            "SELECT c.project_id FROM conversations c
             JOIN project_agent_tools t ON t.project_id = c.project_id
             WHERE c.conversation_id = ?1 AND t.enabled = 1",
            [conversation_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    project
        .map(|id| parse_uuid(&id).map(ProjectId))
        .transpose()
}

/* off: only the origin marker; no token is made */
pub async fn turn_spawn(
    sessions: &McpSessions,
    store: &Store,
    conversation_id: ConversationId,
    run_id: RunId,
    harness: Harness,
) -> Result<TurnSpawn, OpError> {
    let origin = Some(origin_marker(conversation_id));

    if !harness_takes_tools(harness) {
        return Ok(TurnSpawn { origin, mcp: None });
    }

    let project = store
        .read(move |conn| tools_project(conn, conversation_id))
        .await?;
    let Some(project_id) = project else {
        return Ok(TurnSpawn { origin, mcp: None });
    };
    let scope = McpScope {
        conversation_id,
        run_id,
        project_id,
    };
    let mcp = sessions.mint(scope).map_err(OpError::Persistence)?;

    Ok(TurnSpawn { origin, mcp })
}
