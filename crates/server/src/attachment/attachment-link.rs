use markhor_contract::ids::{AttachmentId, CommandId, ConversationId};
use rusqlite::{Connection, params};

use crate::attachment::row::{AttachmentRow, into_row, load, read_raw};
use crate::op_error::OpError;

/* same stored file, another chat; the bytes stay once */
pub fn link_attachments(
    conn: &Connection,
    ids: &[AttachmentId],
    from: ConversationId,
    to: ConversationId,
) -> Result<(), OpError> {
    for id in ids {
        let Some(row) = load(conn, *id)? else {
            return Err(OpError::not_found(format!(
                "attachment {id} is gone; add the file again"
            )));
        };

        if row.conversation_id != from {
            return Err(OpError::invalid(format!(
                "{} belongs to another chat",
                row.reference.name
            )));
        }

        conn.execute(
            "INSERT OR IGNORE INTO attachment_links (attachment_id, conversation_id)
             VALUES (?1, ?2)",
            params![id.to_string(), to.to_string()],
        )?;
    }

    Ok(())
}

pub fn has_link(
    conn: &Connection,
    id: AttachmentId,
    conversation_id: ConversationId,
) -> Result<bool, OpError> {
    let found: i64 = conn.query_row(
        "SELECT COUNT(*) FROM attachment_links WHERE attachment_id = ?1 AND conversation_id = ?2",
        params![id.to_string(), conversation_id.to_string()],
        |row| row.get(0),
    )?;

    Ok(found == 1)
}

/* conditional: a link is sent once */
pub fn claim_link(
    conn: &Connection,
    id: AttachmentId,
    conversation_id: ConversationId,
    command_id: CommandId,
    position: usize,
    as_file: bool,
) -> Result<bool, OpError> {
    let changed = conn.execute(
        "UPDATE attachment_links SET command_id = ?3, position = ?4, as_file = ?5
         WHERE attachment_id = ?1 AND conversation_id = ?2 AND command_id IS NULL",
        params![
            id.to_string(),
            conversation_id.to_string(),
            command_id.to_string(),
            position,
            as_file
        ],
    )?;

    Ok(changed == 1)
}

/* the link's own position and mode replace the owner's */
pub fn linked_claimed_by(
    conn: &Connection,
    command_id: CommandId,
) -> Result<Vec<AttachmentRow>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT a.attachment_id, a.conversation_id, a.name, a.mime, a.kind, a.size, a.width,
             a.height, a.thumbnail IS NOT NULL, a.received, a.state, l.as_file
         FROM attachment_links l JOIN attachments a ON a.attachment_id = l.attachment_id
         WHERE l.command_id = ?1 ORDER BY l.position",
    )?;
    let rows = statement.query_map(params![command_id.to_string()], read_raw)?;
    let mut linked = Vec::new();

    for row in rows {
        linked.push(into_row(row?)?);
    }

    Ok(linked)
}

#[cfg(test)]
#[path = "attachment-link-tests.rs"]
mod tests;
