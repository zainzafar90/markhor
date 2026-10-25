use uuid::Uuid;
use zenro_contract::checkpoint::RestoreSelection;
use zenro_contract::ids::ConversationId;

use crate::op_error::OpError;
use crate::rewind::plan::Facts;
use crate::rewind::service::Rewinds;

pub async fn restore_files(
    rewinds: &Rewinds,
    chat: ConversationId,
    facts: &Facts,
    id: Uuid,
    files: Option<Vec<RestoreSelection>>,
) -> Result<Option<u64>, OpError> {
    let Some(paths) = files.filter(|paths| !paths.is_empty()) else {
        return Ok(None);
    };
    let restored = rewinds
        .checkpoints
        .restore(chat, facts.turn.run_id, id, paths, &rewinds.barriers)
        .await?;

    Ok(Some(restored))
}

pub async fn put_files_back(
    rewinds: &Rewinds,
    chat: ConversationId,
    restored: Option<u64>,
    id: Uuid,
) {
    if restored.is_none() {
        return;
    }

    if let Err(error) = rewinds.checkpoints.undo(chat, id, &rewinds.barriers).await {
        tracing::error!(%chat, %error, "files restored but the rewind failed; undo them by hand");
    }
}
