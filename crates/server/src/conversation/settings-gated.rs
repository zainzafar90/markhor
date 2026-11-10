use markhor_contract::agent_options::AgentOptionsChange;
use markhor_contract::chat_settings::{ChatSettings, ChatSettingsReply};
use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;
use rusqlite::Connection;

use crate::conversation::settings::{apply_requested, apply_settings, change_settings};
use crate::conversation::settings_stored::stored_settings;
use crate::conversation::settings_values::{
    Requested, SettingValues, merged, requested, requested_options,
};
use crate::mcp::sessions::McpSessions;
use crate::op_error::OpError;
use crate::store::handle::Store;
use crate::transfer::moves::refuse_if_leaving;
use crate::warm::chats::{BUSY_LAUNCH_CHANGE, WarmChats};

enum Attempt {
    Applied(ChatSettingsReply),
    ChangesMode,
}

/* mode changes wait for launches reading parent mode */
pub async fn change_settings_gated(
    store: &Store,
    mcp: &McpSessions,
    warm: &WarmChats,
    conversation_id: ConversationId,
    body: ChatSettings,
) -> Result<ChatSettingsReply, OpError> {
    refuse_while_busy(store, warm, conversation_id, requested(&body)?).await?;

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

/* options are launch flags: busy chats refuse */
pub async fn change_agent_options(
    store: &Store,
    warm: &WarmChats,
    conversation_id: ConversationId,
    change: AgentOptionsChange,
) -> Result<ChatSettingsReply, OpError> {
    refuse_while_busy(store, warm, conversation_id, requested_options(&change)?).await?;

    let meta = store.meta();

    store
        .write(move |tx| {
            refuse_if_leaving(tx, conversation_id)?;

            let wanted = requested_options(&change)?;

            apply_requested(
                tx,
                meta,
                conversation_id,
                wanted,
                change.expected_settings_revision,
            )
        })
        .await
}

/* never end background work for a setting */
async fn refuse_while_busy(
    store: &Store,
    warm: &WarmChats,
    conversation_id: ConversationId,
    wanted: Requested,
) -> Result<(), OpError> {
    let stored = store
        .read(move |conn| stored_settings(conn, conversation_id))
        .await?;
    let next = merged(&stored.current, &wanted);

    let Some(busy) = warm
        .busy_parked(conversation_id)
        .filter(|_| next != stored.current)
    else {
        return Ok(());
    };
    let live =
        live_change_only(&stored.current, &next) && warm.fingerprint_in_place(&busy.fingerprint);

    match live {
        true => Ok(()),
        false => Err(OpError::rejected(ErrorCode::RunActive, BUSY_LAUNCH_CHANGE)),
    }
}

/* model and effort alone may apply in place */
fn live_change_only(current: &SettingValues, next: &SettingValues) -> bool {
    current.subagents == next.subagents
        && current.permission_mode == next.permission_mode
        && current.plan == next.plan
        && current.agent_options == next.agent_options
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
