use std::path::PathBuf;

use rusqlite::{Connection, params};
use zenro_contract::harness::Harness;
use zenro_contract::ids::ConversationId;
use zenro_contract::reply::ErrorCode;

use crate::command::receipt::parse_harness;
use crate::composer::catalog::Listed;
use crate::conversation::folder::chat_folder;
use crate::op_error::OpError;
use crate::server_app::App;

fn chat_agent(conn: &Connection, id: ConversationId) -> Result<(Harness, PathBuf), OpError> {
    let folder = chat_folder(conn, id)?;
    let harness: String = conn.query_row(
        "SELECT harness FROM conversations WHERE conversation_id = ?1",
        params![id.to_string()],
        |row| row.get(0),
    )?;

    Ok((parse_harness(&harness)?, PathBuf::from(folder.cwd)))
}

/* the chat's own agent, in the chat's folder */
pub async fn chat_commands(app: &App, id: ConversationId) -> Result<(Harness, Listed), OpError> {
    let (harness, cwd) = app.store.read(move |conn| chat_agent(conn, id)).await?;
    let Some(adapter) = app.submit.adapters.get(harness).cloned() else {
        let message = format!("this server does not run {}", harness.as_str());

        return Err(OpError::rejected(ErrorCode::Unsupported, message));
    };

    Ok((harness, app.commands.list(harness, adapter, &cwd).await))
}
