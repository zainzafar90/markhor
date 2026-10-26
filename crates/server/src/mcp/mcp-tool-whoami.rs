use rusqlite::Connection;
use serde_json::json;

use crate::mcp::children::started_by;
use crate::mcp::failure::McpResult;
use crate::mcp::sessions::McpScope;
use crate::mcp::tool_output::ToolOutput;
use crate::server_app::App;

pub async fn whoami(app: &App, scope: McpScope) -> McpResult<ToolOutput> {
    let value = app.store.read(move |conn| facts(conn, scope)).await?;

    Ok(ToolOutput::plain(value))
}

fn facts(
    conn: &Connection,
    scope: McpScope,
) -> Result<serde_json::Value, crate::op_error::OpError> {
    let (title, harness, model, mode, project): (String, String, String, String, String) = conn
        .query_row(
            "SELECT c.title, c.harness, c.default_model, c.permission_mode, p.name
             FROM conversations c JOIN projects p ON p.project_id = c.project_id
             WHERE c.conversation_id = ?1",
            [scope.conversation_id.to_string()],
            |row| {
                Ok((
                    row.get(0)?,
                    row.get(1)?,
                    row.get(2)?,
                    row.get(3)?,
                    row.get(4)?,
                ))
            },
        )?;
    let parent = started_by(conn, scope.conversation_id)?;

    Ok(json!({
        "chat_id": scope.conversation_id,
        "title": title,
        "agent": harness,
        "model": model,
        "permission_mode": mode,
        "project": { "id": scope.project_id, "name": project },
        "started_by": parent,
        "can_start_chats": parent.is_none()
    }))
}
