use markhor_contract::chat_settings::{ChatSettings, ChatSettingsReply};
use markhor_contract::ids::ConversationId;
use rusqlite::Connection;

use crate::conversation::settings::{apply_settings, change_settings};
use crate::conversation::settings_stored::stored_settings;
use crate::mcp::sessions::McpSessions;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::transfer::moves::refuse_if_leaving;

enum Attempt {
    Applied(ChatSettingsReply),
    ChangesMode,
}

/* any mode change waits for launches, as a launch reads the parent's mode */
pub async fn change_settings_gated(
    store: &Store,
    mcp: &McpSessions,
    conversation_id: ConversationId,
    body: ChatSettings,
) -> Result<ChatSettingsReply, OpError> {
    let meta = store.meta();
    let first = body.clone();
    let attempt = store
        .write(move |tx| {
            refuse_if_leaving(tx, conversation_id)?;

            if changes_mode(tx, conversation_id, &first)? {
                return Ok(Attempt::ChangesMode);
            }

            apply_settings(tx, meta, conversation_id, &first).map(Attempt::Applied)
        })
        .await?;

    match attempt {
        Attempt::Applied(reply) => Ok(reply),
        Attempt::ChangesMode => {
            let _after_any_launch = mcp.lowering().await;

            change_settings(store, conversation_id, body).await
        }
    }
}

fn changes_mode(
    conn: &Connection,
    conversation_id: ConversationId,
    body: &ChatSettings,
) -> Result<bool, OpError> {
    let Some(wanted) = body.permission_mode else {
        return Ok(false);
    };

    Ok(wanted
        != stored_settings(conn, conversation_id)?
            .current
            .permission_mode)
}
