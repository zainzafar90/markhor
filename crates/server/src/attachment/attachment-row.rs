use rusqlite::{Connection, OptionalExtension, Row, params};
use zenro_contract::attachment::{AttachmentKind, AttachmentRef, NewAttachment, UploadState};
use zenro_contract::ids::{AttachmentId, CommandId, ConversationId};

use crate::command::receipt::parse_uuid;
use crate::journal::append::{now, to_i64, to_u64};
use crate::op_error::OpError;

#[derive(Debug, Clone)]
pub struct AttachmentRow {
    pub conversation_id: ConversationId,
    pub reference: AttachmentRef,
    pub received: u64,
    pub state: UploadState,
    pub as_file: bool,
}

const COLUMNS: &str = "attachment_id, conversation_id, name, mime, kind, size, width, height,
    thumbnail IS NOT NULL, received, state, as_file";

pub fn insert_new(
    conn: &Connection,
    conversation_id: ConversationId,
    body: &NewAttachment,
    thumbnail: Option<Vec<u8>>,
) -> Result<(), OpError> {
    let at = now(conn)?;

    conn.execute(
        "INSERT INTO attachments (attachment_id, conversation_id, name, mime, kind, size, width,
             height, thumbnail, state, created_at, updated_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, 'uploading', ?10, ?10)",
        params![
            body.attachment_id.to_string(),
            conversation_id.to_string(),
            body.name,
            body.mime,
            kind_text(body.kind),
            to_i64(body.size)?,
            body.width,
            body.height,
            thumbnail,
            at,
        ],
    )?;

    Ok(())
}

pub fn load(conn: &Connection, id: AttachmentId) -> Result<Option<AttachmentRow>, OpError> {
    let sql = format!("SELECT {COLUMNS} FROM attachments WHERE attachment_id = ?1");
    let raw = conn
        .query_row(&sql, params![id.to_string()], read_raw)
        .optional()?;

    raw.map(into_row).transpose()
}

pub fn claimed_by(conn: &Connection, command_id: CommandId) -> Result<Vec<AttachmentRow>, OpError> {
    let sql = format!("SELECT {COLUMNS} FROM attachments WHERE command_id = ?1 ORDER BY position");
    let mut statement = conn.prepare_cached(&sql)?;
    let rows = statement.query_map(params![command_id.to_string()], read_raw)?;
    let mut claimed = Vec::new();

    for row in rows {
        claimed.push(into_row(row?)?);
    }

    Ok(claimed)
}

/* conditional: a second writer at the same offset loses */
pub fn advance(conn: &Connection, id: AttachmentId, from: u64, to: u64) -> Result<bool, OpError> {
    let changed = conn.execute(
        "UPDATE attachments SET received = ?3, updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE attachment_id = ?1 AND state = 'uploading' AND received = ?2",
        params![id.to_string(), to_i64(from)?, to_i64(to)?],
    )?;

    Ok(changed == 1)
}

pub fn mark_ready(conn: &Connection, id: AttachmentId, mime: &str) -> Result<(), OpError> {
    conn.execute(
        "UPDATE attachments SET state = 'ready', mime = ?2,
             updated_at = strftime('%Y-%m-%dT%H:%M:%fZ', 'now')
         WHERE attachment_id = ?1 AND state = 'uploading' AND received = size",
        params![id.to_string(), mime],
    )?;

    Ok(())
}

pub fn claim(
    conn: &Connection,
    id: AttachmentId,
    command_id: CommandId,
    position: usize,
    as_file: bool,
) -> Result<bool, OpError> {
    let changed = conn.execute(
        "UPDATE attachments SET state = 'claimed', command_id = ?2, position = ?3, as_file = ?4
         WHERE attachment_id = ?1 AND state = 'ready'",
        params![id.to_string(), command_id.to_string(), position, as_file],
    )?;

    Ok(changed == 1)
}

/* claimed rows belong to a message and stay */
pub fn delete_unclaimed(conn: &Connection, id: AttachmentId) -> Result<bool, OpError> {
    let changed = conn.execute(
        "DELETE FROM attachments WHERE attachment_id = ?1 AND state <> 'claimed'",
        params![id.to_string()],
    )?;

    Ok(changed == 1)
}

pub fn thumbnail(conn: &Connection, id: AttachmentId) -> Result<Option<Vec<u8>>, OpError> {
    let bytes = conn
        .query_row(
            "SELECT thumbnail FROM attachments WHERE attachment_id = ?1",
            params![id.to_string()],
            |row| row.get::<_, Option<Vec<u8>>>(0),
        )
        .optional()?;

    Ok(bytes.flatten())
}

struct Raw {
    id: String,
    conversation: String,
    name: String,
    mime: String,
    kind: String,
    size: i64,
    width: Option<u32>,
    height: Option<u32>,
    thumbnail: bool,
    received: i64,
    state: String,
    as_file: bool,
}

fn read_raw(row: &Row<'_>) -> rusqlite::Result<Raw> {
    Ok(Raw {
        id: row.get(0)?,
        conversation: row.get(1)?,
        name: row.get(2)?,
        mime: row.get(3)?,
        kind: row.get(4)?,
        size: row.get(5)?,
        width: row.get(6)?,
        height: row.get(7)?,
        thumbnail: row.get(8)?,
        received: row.get(9)?,
        state: row.get(10)?,
        as_file: row.get(11)?,
    })
}

fn into_row(raw: Raw) -> Result<AttachmentRow, OpError> {
    let state = match raw.state.as_str() {
        "uploading" => UploadState::Uploading,
        "ready" => UploadState::Ready,
        "claimed" => UploadState::Claimed,
        other => {
            return Err(OpError::Persistence(format!(
                "unknown upload state {other}"
            )));
        }
    };
    let kind = match raw.kind.as_str() {
        "image" => AttachmentKind::Image,
        "file" => AttachmentKind::File,
        other => {
            return Err(OpError::Persistence(format!(
                "unknown attachment kind {other}"
            )));
        }
    };

    Ok(AttachmentRow {
        conversation_id: ConversationId(parse_uuid(&raw.conversation)?),
        reference: AttachmentRef {
            attachment_id: AttachmentId(parse_uuid(&raw.id)?),
            name: raw.name,
            mime: raw.mime,
            kind,
            size: to_u64(raw.size)?,
            width: raw.width,
            height: raw.height,
            thumbnail: raw.thumbnail,
        },
        received: to_u64(raw.received)?,
        state,
        as_file: raw.as_file,
    })
}
pub fn kind_text(kind: AttachmentKind) -> &'static str {
    match kind {
        AttachmentKind::Image => "image",
        AttachmentKind::File => "file",
    }
}
