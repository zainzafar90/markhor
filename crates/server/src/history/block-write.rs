use markhor_contract::block::user_block_id;
use markhor_contract::ids::{BlobId, BlockId, CommandId, ConversationId, RunId};
use markhor_contract::reconcile::{ReconcileOutcome, RecoveryNote};
use rusqlite::{Connection, params};

use crate::op_error::OpError;

#[derive(Default)]
pub struct BlockRow {
    pub block_id: String,
    pub command_id: Option<CommandId>,
    pub run_id: Option<RunId>,
    pub kind: &'static str,
    pub text: Option<String>,
    pub tool_id: Option<String>,
    pub name: Option<String>,
    pub input_preview: Option<String>,
    pub input_blob_id: Option<BlobId>,
    pub is_error: Option<bool>,
    pub output_preview: Option<String>,
    pub blob_id: Option<BlobId>,
    pub run_status: Option<&'static str>,
    pub error: Option<String>,
    pub end_reason: Option<&'static str>,
    /* AttachmentRef list as JSON */
    pub attachments: Option<String>,
    pub tool_facts: Option<String>,
}

pub struct ToolOutput {
    pub is_error: bool,
    pub output_preview: String,
    pub blob_id: Option<BlobId>,
}

pub fn insert_block(
    conn: &Connection,
    conversation_id: ConversationId,
    row: BlockRow,
) -> Result<(), OpError> {
    let conversation = conversation_id.to_string();
    let ordinal = allocate_ordinal(conn, &conversation)?;

    conn.execute(
        "INSERT INTO blocks (conversation_id, ordinal, block_id, command_id, run_id, kind, text,
             tool_id, name, input_preview, input_blob_id, is_error, output_preview, blob_id,
             run_status, error, end_reason, attachments, tool_facts)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, ?17, ?18, ?19)",
        params![
            conversation,
            ordinal,
            row.block_id,
            row.command_id.map(|id| id.to_string()),
            row.run_id.map(|id| id.to_string()),
            row.kind,
            row.text,
            row.tool_id,
            row.name,
            row.input_preview,
            row.input_blob_id.map(|id| id.0),
            row.is_error,
            row.output_preview,
            row.blob_id.map(|id| id.0),
            row.run_status,
            row.error,
            row.end_reason,
            row.attachments,
            row.tool_facts,
        ],
    )?;

    Ok(())
}

pub fn append_block_text(
    conn: &Connection,
    conversation_id: ConversationId,
    row: BlockRow,
    chunk: &str,
) -> Result<(), OpError> {
    let appended = conn.execute(
        "UPDATE blocks SET text = text || ?2 WHERE block_id = ?1",
        params![row.block_id, chunk],
    )?;

    if appended == 1 {
        return Ok(());
    }

    insert_block(
        conn,
        conversation_id,
        BlockRow {
            text: Some(chunk.to_owned()),
            ..row
        },
    )
}

pub fn set_tool_output(
    conn: &Connection,
    conversation_id: ConversationId,
    row: BlockRow,
    output: ToolOutput,
) -> Result<(), OpError> {
    let updated = conn.execute(
        "UPDATE blocks SET is_error = ?2, output_preview = ?3, blob_id = ?4 WHERE block_id = ?1",
        params![
            row.block_id,
            output.is_error,
            output.output_preview,
            output.blob_id.as_ref().map(|id| id.0.clone()),
        ],
    )?;

    if updated == 1 {
        return Ok(());
    }

    insert_block(
        conn,
        conversation_id,
        BlockRow {
            input_preview: Some(String::new()),
            is_error: Some(output.is_error),
            output_preview: Some(output.output_preview),
            blob_id: output.blob_id,
            ..row
        },
    )
}

pub fn block_exists(conn: &Connection, block_id: &BlockId) -> Result<bool, OpError> {
    let exists = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM blocks WHERE block_id = ?1)",
        params![block_id.0],
        |row| row.get(0),
    )?;

    Ok(exists)
}

fn allocate_ordinal(conn: &Connection, conversation: &str) -> Result<i64, OpError> {
    Ok(conn.query_row(
        "UPDATE conversations SET next_ordinal = next_ordinal + 1 WHERE conversation_id = ?1
         RETURNING next_ordinal - 1",
        params![conversation],
        |row| row.get(0),
    )?)
}

/* queued message takes its place when it runs */
pub fn move_block_to_end(
    conn: &Connection,
    conversation_id: ConversationId,
    block_id: &BlockId,
) -> Result<(), OpError> {
    let conversation = conversation_id.to_string();
    let ordinal = allocate_ordinal(conn, &conversation)?;

    conn.execute(
        "UPDATE blocks SET ordinal = ?3 WHERE conversation_id = ?1 AND block_id = ?2",
        params![conversation, block_id.0, ordinal],
    )?;

    Ok(())
}

pub fn set_recovery(
    conn: &Connection,
    command_id: CommandId,
    note: &RecoveryNote,
) -> Result<(), OpError> {
    let updated = conn.execute(
        "UPDATE blocks SET recovery_outcome = ?2, recovery_evidence = ?3
         WHERE block_id = ?1 AND kind = 'user_text'",
        params![
            user_block_id(command_id).0,
            outcome_text(note.outcome),
            note.evidence
        ],
    )?;

    if updated != 1 {
        return Err(OpError::Persistence(format!(
            "command {command_id} has no user block for its recovery note"
        )));
    }

    Ok(())
}

fn outcome_text(outcome: ReconcileOutcome) -> &'static str {
    match outcome {
        ReconcileOutcome::NotStarted => "not_started",
        ReconcileOutcome::Completed => "completed",
        ReconcileOutcome::Interrupted => "interrupted",
        ReconcileOutcome::Unknown => "unknown",
    }
}
