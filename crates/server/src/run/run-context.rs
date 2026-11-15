use markhor_contract::context_window::{CompactTrigger, Compacted, Compaction, ContextFill};
use markhor_contract::event::Event;
use markhor_contract::ids::BlockId;
use markhor_contract::mcp_server_state::McpServerState;
use rusqlite::{Connection, OptionalExtension};

use crate::conversation::model_activity::note_model_activity;
use crate::history::block_write::{BlockRow, insert_block};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::usage::chat_context::chat_context;
use crate::usage::chat_mcp::{chat_mcp_reports, reported_by, snapshot_reports};

pub fn record_context(
    conn: &Connection,
    scope: &RunScope,
    fill: ContextFill,
) -> Result<(), OpError> {
    let at = now(conn)?;

    note_model_activity(conn, scope.conversation_id, &at, Some(fill.used_tokens))?;

    scope.journal(conn, &at, Event::RunContext(fill))
}

pub fn record_mcp_server(
    conn: &Connection,
    scope: &RunScope,
    server: McpServerState,
) -> Result<(), OpError> {
    scope.journal(conn, &now(conn)?, Event::RunMcpServer(server))
}

pub fn record_compacting(
    conn: &Connection,
    scope: &RunScope,
    trigger: CompactTrigger,
) -> Result<(), OpError> {
    scope.journal(conn, &now(conn)?, Event::RunCompacting { trigger })
}

pub fn record_commands_changed(conn: &Connection, scope: &RunScope) -> Result<(), OpError> {
    scope.journal(conn, &now(conn)?, Event::RunCommandsChanged {})
}

pub fn record_mcp_snapshot(
    conn: &Connection,
    scope: &RunScope,
    snapshot: Vec<McpServerState>,
) -> Result<(), OpError> {
    let harness: Option<String> = conn
        .query_row(
            "SELECT harness FROM run_dispatches WHERE run_id = ?1",
            [scope.run_id.to_string()],
            |row| row.get(0),
        )
        .optional()?
        .flatten();
    let known = reported_by(
        chat_mcp_reports(conn, scope.conversation_id)?,
        harness.as_deref(),
    );

    for server in snapshot_reports(known, snapshot) {
        record_mcp_server(conn, scope, server)?;
    }

    Ok(())
}

/* an unreported before is the last known fill */
pub fn record_compacted(
    conn: &Connection,
    scope: &RunScope,
    block_id: BlockId,
    (compaction, trigger): (Compaction, Option<CompactTrigger>),
) -> Result<(), OpError> {
    let before_tokens = match compaction.before_tokens {
        Some(before) => Some(before),
        None => chat_context(conn, scope.conversation_id)?.map(|fill| fill.used_tokens),
    };
    let compacted = Compacted {
        block_id: block_id.clone(),
        compaction: Compaction {
            before_tokens,
            ..compaction
        },
        trigger,
    };

    let at = now(conn)?;

    insert_block(
        conn,
        scope.conversation_id,
        compaction_row(block_id, scope, trigger),
    )?;
    note_model_activity(
        conn,
        scope.conversation_id,
        &at,
        compacted.compaction.after_tokens,
    )?;
    scope.journal(conn, &at, Event::RunCompacted(compacted))
}

/* counts live in the journal; reads join it */
fn compaction_row(
    block_id: BlockId,
    scope: &RunScope,
    trigger: Option<CompactTrigger>,
) -> BlockRow {
    BlockRow {
        block_id: block_id.0,
        command_id: Some(scope.command_id),
        run_id: Some(scope.run_id),
        kind: "compaction",
        text: trigger.map(|trigger| trigger.as_str().to_owned()),
        ..BlockRow::default()
    }
}
