use std::time::Duration;

use rusqlite::Connection;
use tokio::sync::watch;
use zenro_contract::ids::AttachmentId;

use crate::attachment::row::load;
use crate::attachment::upload::Uploads;
use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

const SWEEP_EVERY: Duration = Duration::from_secs(15 * 60);

/* partial after 1 h, unsent after 24 h */
const EXPIRED: &str = "SELECT attachment_id FROM attachments
    WHERE (state = 'uploading' AND updated_at < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-1 hour'))
       OR (state = 'ready' AND updated_at < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-24 hours'))";

pub fn expired(conn: &Connection) -> Result<Vec<AttachmentId>, OpError> {
    let mut statement = conn.prepare_cached(EXPIRED)?;
    let rows = statement.query_map([], |row| row.get::<_, String>(0))?;
    let mut ids = Vec::new();

    for row in rows {
        ids.push(AttachmentId(parse_uuid(&row?)?));
    }

    Ok(ids)
}

/* B19: removing a tile deletes its upload */
pub async fn remove_unsent(uploads: &Uploads, id: AttachmentId) -> Result<(), OpError> {
    if uploads.discard(id).await? {
        return Ok(());
    }

    let row = uploads.store.read(move |conn| load(conn, id)).await?;

    match row {
        Some(_) => Err(OpError::invalid(
            "this attachment belongs to a sent message; nothing was removed",
        )),
        None => Ok(()),
    }
}

pub async fn sweep_once(uploads: &Uploads) -> Result<usize, OpError> {
    let ids = uploads.store.read(|conn| expired(conn)).await?;
    let mut removed = 0;

    for id in ids {
        if uploads.discard(id).await? {
            removed += 1;
        }
    }

    Ok(removed)
}

pub async fn sweep_attachments(uploads: Uploads, mut shutdown: watch::Receiver<bool>) {
    loop {
        match sweep_once(&uploads).await {
            Ok(0) => {}
            Ok(removed) => tracing::info!(removed, "removed abandoned attachments"),
            Err(error) => tracing::warn!(%error, "attachment sweep failed; retrying later"),
        }

        tokio::select! {
            () = tokio::time::sleep(SWEEP_EVERY) => {}
            _ = shutdown.changed() => return,
        }
    }
}
