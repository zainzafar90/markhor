use rusqlite::{Connection, params};
use zenro_contract::command::CommandStatus;
use zenro_contract::event::Event;
use zenro_contract::ids::{BlockId, CommandId, ConversationId};
use zenro_contract::run_end::{NoticeKind, RunNotice};

use crate::command::status::command_status;
use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;

pub fn record_notice(
    conn: &Connection,
    scope: &RunScope,
    block_id: BlockId,
    notice: RunNotice,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let row = BlockRow {
        text: Some(notice.text.clone()),
        ..scope.block(block_id.0.clone(), "notice")
    };

    insert_block(conn, scope.conversation_id, row)?;
    forget_lost_session(conn, scope.conversation_id, scope.command_id, notice.kind)?;

    scope.journal(
        conn,
        &at,
        Event::RunNotice {
            block_id,
            kind: notice.kind,
            text: notice.text,
        },
    )
}

/* rebuild shares it; a started run keeps its new id */
pub fn forget_lost_session(
    conn: &Connection,
    conversation_id: ConversationId,
    command_id: CommandId,
    kind: NoticeKind,
) -> Result<(), OpError> {
    if kind != NoticeKind::ContextLost
        || command_status(conn, command_id)? == CommandStatus::Running
    {
        return Ok(());
    }

    conn.execute(
        "UPDATE conversations SET resume_session_id = NULL WHERE conversation_id = ?1",
        params![conversation_id.to_string()],
    )?;

    Ok(())
}
