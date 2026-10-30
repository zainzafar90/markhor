use markhor_contract::command::{CommandKind, CommandStatus};
use markhor_contract::ids::CommandId;
use rusqlite::{Connection, OptionalExtension, params};

use crate::op_error::OpError;
use crate::schedule::settle::on_command_status;

pub fn status_text(status: CommandStatus) -> &'static str {
    match status {
        CommandStatus::Queued => "queued",
        CommandStatus::Dispatching => "dispatching",
        CommandStatus::Running => "running",
        CommandStatus::Completed => "completed",
        CommandStatus::Failed => "failed",
        CommandStatus::Interrupted => "interrupted",
        CommandStatus::DispatchUnknown => "dispatch_unknown",
        CommandStatus::Cancelled => "cancelled",
        CommandStatus::Steering => "steering",
        CommandStatus::Delivered => "delivered",
    }
}

pub fn parse_status(text: &str) -> Result<CommandStatus, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored command status {text}")))
}

pub fn parse_kind(text: &str) -> Result<CommandKind, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("unknown stored command kind {text}")))
}

pub fn command_status(conn: &Connection, command_id: CommandId) -> Result<CommandStatus, OpError> {
    let status: Option<String> = conn
        .query_row(
            "SELECT status FROM command_states WHERE command_id = ?1",
            params![command_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    match status {
        Some(status) => parse_status(&status),
        None => Err(OpError::Persistence(format!(
            "receipt {command_id} has no state row"
        ))),
    }
}

pub fn set_status(
    conn: &Connection,
    command_id: CommandId,
    status: CommandStatus,
) -> Result<(), OpError> {
    let changed = conn.execute(
        "UPDATE command_states SET status = ?2 WHERE command_id = ?1",
        params![command_id.to_string(), status_text(status)],
    )?;

    if changed != 1 {
        return Err(OpError::Persistence(format!(
            "command {command_id} missing while setting status"
        )));
    }

    on_command_status(conn, command_id, status)
}
