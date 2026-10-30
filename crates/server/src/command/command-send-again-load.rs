use markhor_contract::command::CommandStatus;
use markhor_contract::ids::{AttachmentId, CommandId, ConversationId};
use rusqlite::{Connection, Transaction, params};

use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;

pub struct Original {
    pub conversation_id: ConversationId,
    pub text: String,
    pub model: Option<String>,
    pub status: CommandStatus,
    pub resolution: Option<String>,
    pub is_steer: bool,
}

pub fn load_original(tx: &Connection, command_id: CommandId) -> Result<Original, OpError> {
    let row = tx.query_row(
        "SELECT r.conversation_id, r.text, r.model, s.status, s.resolution, r.kind
         FROM receipts r JOIN command_states s ON s.command_id = r.command_id
         WHERE r.command_id = ?1 AND r.kind IN ('queue_next', 'steer')",
        params![command_id.to_string()],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, String>(5)?,
            ))
        },
    );
    let (conversation, text, model, status, resolution, kind) = match row {
        Ok(row) => row,
        Err(rusqlite::Error::QueryReturnedNoRows) => {
            return Err(OpError::not_found("no queued execution with that id"));
        }
        Err(error) => return Err(error.into()),
    };

    Ok(Original {
        conversation_id: ConversationId(parse_uuid(&conversation)?),
        text,
        model,
        status: crate::command::status::parse_status(&status)?,
        resolution,
        is_steer: kind == "steer",
    })
}

/* frees files for the new claim */
pub fn release_attachments(
    tx: &Transaction<'_>,
    command_id: CommandId,
) -> Result<(Vec<AttachmentId>, bool), OpError> {
    let mut statement = tx.prepare(
        "SELECT attachment_id, as_file FROM (
             SELECT attachment_id, position, as_file FROM attachments WHERE command_id = ?1
             UNION ALL
             SELECT attachment_id, position, as_file FROM attachment_links WHERE command_id = ?1
         ) ORDER BY position",
    )?;
    let rows = statement.query_map(params![command_id.to_string()], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, bool>(1)?))
    })?;
    let mut ids = Vec::new();
    let mut as_file = false;

    for row in rows {
        let (id, file) = row?;

        ids.push(AttachmentId(parse_uuid(&id)?));
        as_file |= file;
    }

    tx.execute(
        "UPDATE attachments SET state = 'ready', command_id = NULL, position = NULL, as_file = 0
         WHERE command_id = ?1",
        params![command_id.to_string()],
    )?;
    tx.execute(
        "UPDATE attachment_links SET command_id = NULL, position = NULL, as_file = 0
         WHERE command_id = ?1",
        params![command_id.to_string()],
    )?;

    Ok((ids, as_file))
}
