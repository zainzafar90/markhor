use markhor_contract::block::user_block_id;
use markhor_contract::command::{CommandKind, CommandStatus};
use markhor_contract::event::{AcceptedCommand, RunEndStatus};
use rusqlite::{Connection, params};

use crate::history::block_write::move_block_to_end;
use crate::op_error::OpError;
use crate::rebuild::blocks::{EventRow, user_block};
use crate::rebuild::conversation_column::ConversationColumn;
use crate::rebuild::state::{insert_command, set_conversation};
use crate::run::steer::{mark_delivered, mark_requeued};

/* mirrors accept: interrupt, steer, queue */
pub fn replay_accepted(
    conn: &Connection,
    row: &EventRow,
    accepted: AcceptedCommand,
) -> Result<(), OpError> {
    let receipt = &accepted.receipt;

    match receipt.kind {
        CommandKind::Interrupt => insert_command(conn, receipt, CommandStatus::Completed),
        CommandKind::Steer => {
            insert_command(conn, receipt, CommandStatus::Steering)?;
            user_block(conn, row, receipt.command_id, accepted.text, &[])
        }
        CommandKind::QueueNext => {
            insert_command(conn, receipt, CommandStatus::Queued)?;
            set_conversation(
                conn,
                row.conversation_id,
                ConversationColumn::NextPosition,
                None,
            )?;
            user_block(
                conn,
                row,
                receipt.command_id,
                accepted.text,
                &accepted.attachments,
            )
        }
    }
}

pub fn replay_requeued(conn: &Connection, row: &EventRow, position: u64) -> Result<(), OpError> {
    mark_requeued(conn, row.command()?, position)?;
    set_conversation(
        conn,
        row.conversation_id,
        ConversationColumn::NextPosition,
        None,
    )
}

pub fn replay_delivered(conn: &Connection, row: &EventRow) -> Result<(), OpError> {
    let command_id = row.command()?;

    mark_delivered(conn, command_id)?;
    move_block_to_end(conn, row.conversation_id, &user_block_id(command_id))
}

pub fn replay_promoted(conn: &Connection, row: &EventRow) -> Result<(), OpError> {
    let command_id = row.command()?;

    conn.execute(
        "UPDATE command_states SET status = 'steering', steer_run_id = ?2 WHERE command_id = ?1",
        params![command_id.to_string(), row.run()?.to_string()],
    )?;
    move_block_to_end(conn, row.conversation_id, &user_block_id(command_id))
}

pub fn ended_status(status: RunEndStatus) -> CommandStatus {
    match status {
        RunEndStatus::Completed => CommandStatus::Completed,
        RunEndStatus::Failed => CommandStatus::Failed,
        RunEndStatus::Interrupted => CommandStatus::Interrupted,
    }
}
