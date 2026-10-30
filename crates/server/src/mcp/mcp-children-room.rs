use markhor_contract::ids::{CommandId, ConversationId};
use rusqlite::Connection;

use crate::command::receipt::find_receipt;
use crate::mcp::children::{
    LIVE_CHILD, MAX_LIVE_CHILDREN, MAX_LIVE_CHILDREN_PER_SERVER, live_children,
    live_children_on_server,
};
use crate::op_error::OpError;

/* a message wakes a finished child only while the live caps have room */
pub fn require_room_to_wake(
    conn: &Connection,
    parent: ConversationId,
    child: ConversationId,
    command: CommandId,
) -> Result<(), OpError> {
    if find_receipt(conn, command)?.is_some() || is_live(conn, child)? {
        return Ok(());
    }

    require_live_room(conn, parent)
}

pub fn require_live_room(conn: &Connection, parent: ConversationId) -> Result<(), OpError> {
    if live_children(conn, parent)? >= MAX_LIVE_CHILDREN {
        return Err(OpError::invalid(format!(
            "at most {MAX_LIVE_CHILDREN} chats you started can be live; wait for one to finish"
        )));
    }

    if live_children_on_server(conn)? >= MAX_LIVE_CHILDREN_PER_SERVER {
        return Err(OpError::invalid(format!(
            "this server already runs {MAX_LIVE_CHILDREN_PER_SERVER} agent-made chats"
        )));
    }

    Ok(())
}

fn is_live(conn: &Connection, child: ConversationId) -> Result<bool, OpError> {
    let live = conn.query_row(
        &format!(
            "SELECT EXISTS (SELECT 1 FROM conversations c
             WHERE c.conversation_id = ?1 AND {LIVE_CHILD})"
        ),
        [child.to_string()],
        |row| row.get(0),
    )?;

    Ok(live)
}
