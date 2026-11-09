use markhor_contract::ids::{ConversationId, TransferId};
use markhor_contract::reply::ErrorCode;
use markhor_contract::transfer_link::{ChatMove, MoveDirection, MoveStage};
use rusqlite::{Connection, OptionalExtension, params};

use crate::command::active::active_run;
use crate::command::receipt::parse_uuid;
use crate::op_error::OpError;
use crate::worktree::add::branch_for;

pub const MOVE_COLUMNS: &str =
    "m.transfer_id, m.direction, m.stage, m.machine, m.other_conversation_id";

pub type Raw = (String, String, String, String, Option<String>);

pub fn read_raw(row: &rusqlite::Row<'_>, start: usize) -> rusqlite::Result<Raw> {
    Ok((
        row.get(start)?,
        row.get(start + 1)?,
        row.get(start + 2)?,
        row.get(start + 3)?,
        row.get(start + 4)?,
    ))
}

pub fn parse_move(raw: Raw) -> Result<ChatMove, OpError> {
    let (transfer, direction, stage, machine, other) = raw;
    let direction = match direction.as_str() {
        "from" => MoveDirection::From,
        "to" => MoveDirection::To,
        other => {
            return Err(OpError::Persistence(format!(
                "unknown move direction {other}"
            )));
        }
    };
    let stage = match stage.as_str() {
        "moving" => MoveStage::Moving,
        "moved" => MoveStage::Moved,
        other => return Err(OpError::Persistence(format!("unknown move stage {other}"))),
    };

    Ok(ChatMove {
        transfer_id: TransferId(parse_uuid(&transfer)?),
        direction,
        stage,
        machine,
        other_conversation_id: other
            .map(|id| parse_uuid(&id).map(ConversationId))
            .transpose()?,
        branch_note: None,
    })
}

/* markhor's branch means the name was taken */
pub fn with_branch_note(
    mut link: ChatMove,
    chat: ConversationId,
    branch: Option<&str>,
) -> ChatMove {
    if link.direction == MoveDirection::From && branch == Some(branch_for(chat).as_str()) {
        link.branch_note =
            Some("The branch name was taken here, so this chat uses a markhor branch".to_owned());
    }

    link
}

/* arrived-then-left chats show leaving, which wins */
pub fn read_move(conn: &Connection, chat: ConversationId) -> Result<Option<ChatMove>, OpError> {
    let raw = conn
        .query_row(
            &format!(
                "SELECT {MOVE_COLUMNS} FROM chat_moves m WHERE m.conversation_id = ?1
                 ORDER BY m.direction DESC LIMIT 1"
            ),
            params![chat.to_string()],
            |row| read_raw(row, 0),
        )
        .optional()?;

    raw.map(parse_move).transpose()
}

/* only a move taking the chat away locks */
pub fn read_leaving(conn: &Connection, chat: ConversationId) -> Result<Option<ChatMove>, OpError> {
    Ok(read_move(conn, chat)?.filter(|link| link.direction == MoveDirection::To))
}

/* sends wait during a move, stop once moved */
pub fn refuse_if_leaving(conn: &Connection, chat: ConversationId) -> Result<(), OpError> {
    let Some(link) = read_leaving(conn, chat)? else {
        return Ok(());
    };

    match (link.direction, link.stage) {
        (MoveDirection::From, _) => Ok(()),
        (MoveDirection::To, MoveStage::Moving) => Err(OpError::rejected(
            ErrorCode::ChatMoving,
            format!("Moving to {}…", link.machine),
        )),
        (MoveDirection::To, MoveStage::Moved) => Err(OpError::rejected(
            ErrorCode::ChatMoving,
            format!("Moved to {}. Continue in the new chat", link.machine),
        )),
    }
}

pub fn has_active_run(conn: &Connection, chat: ConversationId) -> Result<bool, OpError> {
    Ok(active_run(conn, chat)?.is_some())
}

/* in caller's transaction; same transfer relocks harmlessly */
pub fn lock_chat(
    conn: &Connection,
    chat: ConversationId,
    transfer: TransferId,
    machine: &str,
) -> Result<(), OpError> {
    if let Some(link) = read_leaving(conn, chat)? {
        if link.transfer_id == transfer {
            return Ok(());
        }

        return Err(OpError::rejected(
            ErrorCode::ChatMoving,
            "this chat is already moving",
        ));
    }

    if has_active_run(conn, chat)? {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "Wait for the turn to end, or Stop it",
        ));
    }

    conn.execute(
        "INSERT INTO chat_moves (conversation_id, transfer_id, direction, stage, machine)
         VALUES (?1, ?2, 'to', 'moving', ?3)",
        params![chat.to_string(), transfer.to_string(), machine],
    )?;

    Ok(())
}

/* only the holder's transfer releases; moved stays moved */
pub fn unlock_chat(
    conn: &Connection,
    chat: ConversationId,
    transfer: TransferId,
) -> Result<bool, OpError> {
    let released = conn.execute(
        "DELETE FROM chat_moves WHERE conversation_id = ?1 AND transfer_id = ?2
         AND direction = 'to' AND stage = 'moving'",
        params![chat.to_string(), transfer.to_string()],
    )?;

    Ok(released == 1)
}

pub fn record_moved(
    conn: &Connection,
    chat: ConversationId,
    link: &ChatMove,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO chat_moves (conversation_id, transfer_id, direction, stage, machine,
             other_conversation_id)
         VALUES (?1, ?2, ?3, 'moved', ?4, ?5)
         ON CONFLICT (conversation_id, direction) DO UPDATE SET stage = 'moved', machine = ?4,
             other_conversation_id = ?5
         WHERE chat_moves.transfer_id = ?2",
        params![
            chat.to_string(),
            link.transfer_id.to_string(),
            if link.direction == MoveDirection::To {
                "to"
            } else {
                "from"
            },
            link.machine,
            link.other_conversation_id.map(|id| id.to_string()),
        ],
    )?;

    Ok(())
}

#[cfg(test)]
#[path = "transfer-moves-tests.rs"]
mod tests;
