use markhor_contract::block::approval_block_id;
use markhor_contract::event::Event;
use markhor_contract::ids::ApprovalId;
use rusqlite::{Connection, params};

use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::run::tools::preview;

/* approval row, block and event commit together */
pub fn record_approval(
    conn: &Connection,
    scope: &RunScope,
    native_id: String,
    tool_name: String,
    summary: String,
    can_allow_session: bool,
    origin: Option<String>,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let approval_id = ApprovalId::new_v7();
    let (summary, _) = preview(&summary);
    let summary = summary.to_owned();

    let inserted = conn.execute(
        "INSERT INTO approvals (approval_id, conversation_id, command_id, run_id, native_id,
             tool_name, summary, status, requested_at, can_allow_session)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'pending', ?8, ?9)
         ON CONFLICT (run_id, native_id) DO NOTHING",
        params![
            approval_id.to_string(),
            scope.conversation_id.to_string(),
            scope.command_id.to_string(),
            scope.run_id.to_string(),
            native_id,
            tool_name,
            summary,
            at,
            can_allow_session,
        ],
    )?;

    if inserted == 0 {
        tracing::warn!(run_id = %scope.run_id, %native_id, "duplicate approval request ignored");

        return Ok(());
    }

    let row = BlockRow {
        block_id: approval_block_id(approval_id).0,
        command_id: Some(scope.command_id),
        run_id: Some(scope.run_id),
        kind: "approval",
        /* the unused text column holds the origin */
        text: origin.clone(),
        ..BlockRow::default()
    };

    insert_block(conn, scope.conversation_id, row)?;

    let event = Event::RunApprovalRequested {
        approval_id,
        tool_name,
        summary,
        can_allow_session,
        origin,
    };

    scope.journal(conn, &at, event)
}
