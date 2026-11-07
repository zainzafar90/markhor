use std::path::PathBuf;

use markhor_contract::acp_agent::AcpAgentId;
use markhor_contract::harness::Harness;
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use rusqlite::{Connection, params};

use crate::command::receipt::parse_harness;
use crate::composer::catalog::Listed;
use crate::conversation::acp::stored_acp_agent;
use crate::conversation::folder::chat_folder;
use crate::op_error::OpError;
use crate::server_app::App;

type ChatAgent = (Harness, Option<AcpAgentId>, PathBuf);

pub fn chat_agent(conn: &Connection, id: ConversationId) -> Result<ChatAgent, OpError> {
    let folder = chat_folder(conn, id)?;
    let (harness, acp_agent): (String, Option<String>) = conn.query_row(
        "SELECT harness, acp_agent FROM conversations WHERE conversation_id = ?1",
        params![id.to_string()],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    Ok((
        parse_harness(&harness)?,
        stored_acp_agent(acp_agent)?,
        PathBuf::from(folder.cwd),
    ))
}

fn unsupported(harness: Harness) -> OpError {
    let message = format!("this server does not run {}", harness.as_str());

    OpError::rejected(ErrorCode::Unsupported, message)
}

/* the chat's own agent, in the chat's folder */
pub async fn chat_commands(app: &App, id: ConversationId) -> Result<(Harness, Listed), OpError> {
    let (harness, agent, cwd) = app.store.read(move |conn| chat_agent(conn, id)).await?;
    let adapters = &app.submit.adapters;
    let adapter = match &agent {
        Some(agent) => adapters.acp_agent(agent),
        None => adapters.get(harness).cloned(),
    };
    let Some(adapter) = adapter else {
        return Err(unsupported(harness));
    };

    Ok((
        harness,
        app.commands.list((harness, agent), adapter, &cwd).await,
    ))
}
