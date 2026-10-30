use std::time::Duration;

use markhor_contract::ids::AttachmentId;
use rusqlite::{Connection, params};
use tokio::sync::watch;

use crate::attachment::files::blocking;
use crate::attachment::row::load;
use crate::attachment::upload::Uploads;
use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

const SWEEP_EVERY: Duration = Duration::from_secs(15 * 60);

const BATCH: usize = 100;

/* partial after 1 h, unsent after 24 h; a sent file stays */
macro_rules! is_expired {
    () => {
        "((state = 'uploading'
            AND updated_at < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-1 hour'))
        OR (state = 'ready'
            AND updated_at < strftime('%Y-%m-%dT%H:%M:%fZ', 'now', '-24 hours')))
        AND NOT EXISTS (SELECT 1 FROM attachment_links l
                        WHERE l.attachment_id = attachments.attachment_id
                          AND l.command_id IS NOT NULL)"
    };
}

pub fn expired(conn: &Connection) -> Result<Vec<AttachmentId>, OpError> {
    let mut statement = conn.prepare_cached(concat!(
        "SELECT attachment_id FROM attachments WHERE ",
        is_expired!(),
        " LIMIT ?1"
    ))?;
    let rows = statement.query_map([BATCH], |row| row.get::<_, String>(0))?;
    let mut ids = Vec::new();

    for row in rows {
        ids.push(AttachmentId(parse_uuid(&row?)?));
    }

    Ok(ids)
}

fn delete_expired(conn: &Connection, id: AttachmentId) -> Result<bool, OpError> {
    let changed = conn.execute(
        concat!(
            "DELETE FROM attachments WHERE attachment_id = ?1 AND ",
            is_expired!()
        ),
        params![id.to_string()],
    )?;

    Ok(changed == 1)
}

/* expiry is rechecked under the upload lock */
async fn discard_expired(uploads: &Uploads, id: AttachmentId) -> Result<bool, OpError> {
    let held = uploads.clone();

    uploads
        .dir
        .serialized(id, async move {
            let removed = held.store.write(move |tx| delete_expired(tx, id)).await?;
            let dir = held.dir.clone();

            if removed {
                blocking(move || dir.remove(id)).await?;
            }

            Ok(removed)
        })
        .await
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

pub async fn sweep_once(
    uploads: &Uploads,
    shutdown: &watch::Receiver<bool>,
) -> Result<usize, OpError> {
    let mut removed = 0;

    loop {
        let ids = uploads.store.read(|conn| expired(conn)).await?;
        let mut batch = 0;

        for id in ids {
            if discard_expired(uploads, id).await? {
                batch += 1;
            }
        }

        removed += batch;

        if batch == 0 || *shutdown.borrow() {
            return Ok(removed);
        }
    }
}

pub async fn sweep_attachments(uploads: Uploads, mut shutdown: watch::Receiver<bool>) {
    loop {
        match sweep_once(&uploads, &shutdown).await {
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

#[cfg(test)]
#[path = "attachment-sweep-tests.rs"]
mod tests;
