use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::ids::ConversationId;
use markhor_contract::reply::ErrorCode;

use crate::http::error::ApiError;
use crate::http::file_routes::chat_root_of;
use crate::http::file_write_held::save_holding;
use crate::http::write_routes::parse_id;
use crate::op_error::OpError;
use crate::server_app::App;

/* a write waits briefly for the folder lock */
const LOCK_WAIT: Duration = Duration::from_secs(20);

pub fn edits_off() -> OpError {
    OpError::rejected(
        ErrorCode::Unsupported,
        "file edits are turned off for this server",
    )
}

/* same gates as a save */
pub async fn write_in_chat_folder<T: Send + 'static>(
    app: &Arc<App>,
    conversation_id: &str,
    work: impl FnOnce(&Path) -> Result<T, OpError> + Send + 'static,
) -> Result<(ConversationId, T), ApiError> {
    let env = app.environment_id();
    let fail = |error: OpError| ApiError::from_op(env, error);

    if !app.file_edits.enabled() {
        return Err(fail(edits_off()));
    }

    let id = ConversationId(parse_id(env, conversation_id)?);
    let root = chat_root_of(app, id).await?;
    let folder = root.to_string_lossy().into_owned();
    let guard = app
        .folder_locks
        .acquire_or_busy(&folder, LOCK_WAIT)
        .await
        .map_err(fail)?;
    let edits = Arc::clone(app);
    let done = save_holding(guard, move || {
        /* the switch may have turned off while queued */
        if !edits.file_edits.enabled() {
            return Err(edits_off());
        }

        work(&root)
    })
    .await
    .map_err(|error| {
        tracing::info!(conversation_id = %id, code = ?error.code(), "file write not done");

        fail(error)
    })?;

    Ok((id, done))
}
