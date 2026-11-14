use markhor_contract::attachment::{AttachmentKind, AttachmentRef};
use markhor_contract::ids::{AttachmentId, ConversationId};
use markhor_contract::tool_image::{
    MAX_CHAT_TOOL_IMAGE_BYTES, MAX_TOOL_IMAGE_BYTES, MAX_TOOL_IMAGES, ToolImage,
};
use rusqlite::{Connection, params};

use crate::attachment::files::{AttachmentDir, blocking};
use crate::attachment::sniff::sniff_image;
use crate::journal::append::{now, to_i64, to_u64};
use crate::op_error::OpError;
use crate::store::handle::Store;

/* a stored file waiting for its row */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeptImage {
    pub id: AttachmentId,
    pub mime: &'static str,
    pub size: u64,
}

/* in order: sniffed, at most four, each within the size cap */
fn acceptable(images: Vec<ToolImage>) -> Vec<(&'static str, Vec<u8>)> {
    images
        .into_iter()
        .take(MAX_TOOL_IMAGES)
        .filter(|image| image.data.len() <= MAX_TOOL_IMAGE_BYTES)
        .filter_map(|image| Some((sniff_image(&image.data)?, image.data)))
        .collect()
}

/* images that still fit the chat's budget */
fn within_budget(sizes: &[u64], used: u64) -> usize {
    let mut total = used;

    sizes
        .iter()
        .take_while(|size| {
            total += **size;

            total <= MAX_CHAT_TOOL_IMAGE_BYTES
        })
        .count()
}

fn chat_used(conn: &Connection, chat: ConversationId) -> Result<u64, OpError> {
    let used: i64 = conn.query_row(
        "SELECT COALESCE(SUM(a.size), 0) FROM attachments a
         JOIN blocks b ON b.block_id = a.command_id
         WHERE a.conversation_id = ?1 AND b.kind = 'tool'",
        params![chat.to_string()],
        |row| row.get(0),
    )?;

    to_u64(used)
}

/* files first, rows with the result; a failed write drops that image */
pub async fn keep_files(
    store: &Store,
    dir: &AttachmentDir,
    chat: ConversationId,
    images: Vec<ToolImage>,
) -> Result<Vec<KeptImage>, OpError> {
    let accepted = acceptable(images);

    if accepted.is_empty() {
        return Ok(Vec::new());
    }

    let used = store.read(move |conn| chat_used(conn, chat)).await?;
    let sizes: Vec<u64> = accepted.iter().map(|(_, data)| data.len() as u64).collect();
    let fits = within_budget(&sizes, used);
    let dir = dir.clone();

    blocking(move || Ok(write_all(&dir, accepted.into_iter().take(fits)))).await
}

fn write_all(
    dir: &AttachmentDir,
    images: impl Iterator<Item = (&'static str, Vec<u8>)>,
) -> Vec<KeptImage> {
    let mut kept = Vec::new();

    for (mime, data) in images {
        let id = AttachmentId::new_v7();
        let size = data.len() as u64;
        let written = dir
            .write_at(id, 0, &data)
            .and_then(|()| dir.finish(id, size));

        match written {
            Ok(()) => kept.push(KeptImage { id, mime, size }),
            Err(error) => {
                tracing::warn!(%error, "a tool image was not stored");

                if let Err(cleanup) = dir.remove(id) {
                    tracing::warn!(%cleanup, "a partial tool image was not removed");
                }
            }
        }
    }

    kept
}

/* the result was not recorded: its files go too */
pub async fn discard_files(dir: &AttachmentDir, kept: Vec<KeptImage>) -> Result<(), OpError> {
    let dir = dir.clone();

    blocking(move || {
        for image in kept {
            dir.remove(image.id)?;
        }

        Ok(())
    })
    .await
}

fn extension(mime: &str) -> &'static str {
    match mime {
        "image/png" => "png",
        "image/jpeg" => "jpg",
        "image/gif" => "gif",
        _ => "webp",
    }
}

/* claimed by the tool block, so nothing sweeps or resends them */
pub fn insert_rows(
    conn: &Connection,
    chat: ConversationId,
    block_id: &str,
    kept: &[KeptImage],
) -> Result<Vec<AttachmentRef>, OpError> {
    let at = now(conn)?;
    let mut refs = Vec::with_capacity(kept.len());

    for (position, image) in kept.iter().enumerate() {
        let name = format!("tool-image-{}.{}", position + 1, extension(image.mime));

        conn.execute(
            "INSERT INTO attachments (attachment_id, conversation_id, name, mime, kind, size,
                 received, state, command_id, position, created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, 'image', ?5, ?5, 'claimed', ?6, ?7, ?8, ?8)",
            params![
                image.id.to_string(),
                chat.to_string(),
                name,
                image.mime,
                to_i64(image.size)?,
                block_id,
                position,
                at,
            ],
        )?;

        refs.push(AttachmentRef {
            attachment_id: image.id,
            name,
            mime: image.mime.to_owned(),
            kind: AttachmentKind::Image,
            size: image.size,
            width: None,
            height: None,
            thumbnail: false,
            as_file: false,
        });
    }

    Ok(refs)
}

#[cfg(test)]
#[path = "attachment-tool-image-tests.rs"]
mod tests;
