use markhor_contract::event::{ApprovalStatus, Event};
use markhor_contract::ids::{ApprovalId, CommandId, ConversationId, RunId};
use rusqlite::{Connection, Row};

use crate::command::receipt::parse_uuid;
use crate::journal::append::{NewEvent, append};
use crate::op_error::OpError;
use crate::store::open::EnvironmentMeta;

pub const SCOPE_COLUMNS: &str = "approval_id, conversation_id, command_id, run_id, native_id";

#[derive(Debug, Clone)]
pub struct ApprovalScope {
    pub approval_id: ApprovalId,
    pub conversation_id: ConversationId,
    pub command_id: CommandId,
    pub run_id: RunId,
    pub native_id: String,
}

pub type RawScope = (String, String, String, String, String);

pub fn read_scope(row: &Row<'_>) -> rusqlite::Result<RawScope> {
    Ok((
        row.get(0)?,
        row.get(1)?,
        row.get(2)?,
        row.get(3)?,
        row.get(4)?,
    ))
}

pub fn into_scope(raw: RawScope) -> Result<ApprovalScope, OpError> {
    let (approval_id, conversation_id, command_id, run_id, native_id) = raw;

    Ok(ApprovalScope {
        approval_id: ApprovalId(parse_uuid(&approval_id)?),
        conversation_id: ConversationId(parse_uuid(&conversation_id)?),
        command_id: CommandId(parse_uuid(&command_id)?),
        run_id: RunId(parse_uuid(&run_id)?),
        native_id,
    })
}

pub fn journal_resolved(
    conn: &Connection,
    meta: EnvironmentMeta,
    at: &str,
    scope: &ApprovalScope,
    status: ApprovalStatus,
) -> Result<(), OpError> {
    let new = NewEvent {
        conversation_id: scope.conversation_id,
        run_id: Some(scope.run_id),
        command_id: Some(scope.command_id),
        event: Event::RunApprovalResolved {
            approval_id: scope.approval_id,
            status,
        },
    };

    append(conn, meta, at, new).map(|_| ())
}
