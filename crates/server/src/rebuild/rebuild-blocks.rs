use markhor_contract::attachment::AttachmentRef;
use markhor_contract::block::{approval_block_id, run_status_block_id, tool_block_id};
use markhor_contract::event::{EventEnvelope, RunEndStatus};
use markhor_contract::ids::{ApprovalId, BlobId, BlockId, CommandId, ConversationId, RunId, Seq};
use markhor_contract::run_end::{EndReason, NoticeKind};
use markhor_contract::tool_facts::ToolFacts;
use rusqlite::{Connection, params};

use crate::history::block_facts::facts_column;
use crate::history::block_write::{
    BlockRow, ToolOutput, append_block_text, block_exists, insert_block, set_tool_output,
};
use crate::op_error::OpError;
use crate::queue::state::insert_user_block;
use crate::rebuild::state::one_approval;
use crate::run::end_status::end_status_text;
use crate::run::notice::forget_lost_session;

pub struct EventRow {
    pub conversation_id: ConversationId,
    pub command_id: Option<CommandId>,
    pub run_id: Option<RunId>,
    pub seq: Seq,
    pub at: String,
}

impl EventRow {
    pub fn from(envelope: &EventEnvelope, conversation_id: ConversationId) -> Self {
        Self {
            conversation_id,
            command_id: envelope.command_id,
            run_id: envelope.run_id,
            seq: envelope.seq,
            at: envelope.at.clone(),
        }
    }

    pub fn command(&self) -> Result<CommandId, OpError> {
        self.command_id
            .ok_or_else(|| OpError::Persistence(format!("event {} has no command_id", self.seq)))
    }

    pub fn run(&self) -> Result<RunId, OpError> {
        self.run_id
            .ok_or_else(|| OpError::Persistence(format!("event {} has no run_id", self.seq)))
    }

    fn block(&self, block_id: BlockId, kind: &'static str) -> BlockRow {
        BlockRow {
            block_id: block_id.0,
            command_id: self.command_id,
            run_id: self.run_id,
            kind,
            ..BlockRow::default()
        }
    }
}

pub fn user_block(
    conn: &Connection,
    row: &EventRow,
    command_id: CommandId,
    text: String,
    attachments: &[AttachmentRef],
) -> Result<(), OpError> {
    insert_user_block(conn, row.conversation_id, command_id, &text, attachments)
}

pub fn text_block(
    conn: &Connection,
    row: &EventRow,
    block_id: BlockId,
    kind: &'static str,
    text: &str,
) -> Result<(), OpError> {
    append_block_text(conn, row.conversation_id, row.block(block_id, kind), text)
}

pub fn tool_call_block(
    conn: &Connection,
    row: &EventRow,
    tool_id: String,
    name: String,
    input_preview: String,
    input_blob_id: Option<BlobId>,
    facts: ToolFacts,
) -> Result<(), OpError> {
    let block_id = tool_block_id(row.run()?, &tool_id);

    if block_exists(conn, &block_id)? {
        return Ok(());
    }

    let block = BlockRow {
        tool_id: Some(tool_id),
        name: Some(name),
        input_preview: Some(input_preview),
        input_blob_id,
        tool_facts: facts_column(&facts)?,
        ..row.block(block_id, "tool")
    };

    insert_block(conn, row.conversation_id, block)
}

pub fn tool_result_block(
    conn: &Connection,
    row: &EventRow,
    tool_id: String,
    is_error: bool,
    output_preview: String,
    blob_id: Option<BlobId>,
) -> Result<(), OpError> {
    let block = BlockRow {
        tool_id: Some(tool_id.clone()),
        name: Some(String::new()),
        ..row.block(tool_block_id(row.run()?, &tool_id), "tool")
    };
    let output = ToolOutput {
        is_error,
        output_preview,
        blob_id,
    };

    set_tool_output(conn, row.conversation_id, block, output)
}

pub fn end_block(
    conn: &Connection,
    row: &EventRow,
    status: RunEndStatus,
    error: Option<String>,
    reason: Option<EndReason>,
) -> Result<(), OpError> {
    let block = BlockRow {
        run_status: Some(end_status_text(status)),
        error,
        end_reason: reason.map(EndReason::as_str),
        ..row.block(run_status_block_id(row.run()?), "run_status")
    };

    insert_block(conn, row.conversation_id, block)
}

/* mirrors record_notice, lost session included */
pub fn notice_block(
    conn: &Connection,
    row: &EventRow,
    block_id: BlockId,
    kind: NoticeKind,
    text: String,
) -> Result<(), OpError> {
    let block = BlockRow {
        text: Some(text),
        ..row.block(block_id, "notice")
    };

    insert_block(conn, row.conversation_id, block)?;
    forget_lost_session(conn, row.conversation_id, row.command()?, kind)
}

pub fn compaction_block(
    conn: &Connection,
    row: &EventRow,
    block_id: BlockId,
) -> Result<(), OpError> {
    insert_block(conn, row.conversation_id, row.block(block_id, "compaction"))
}

/* native_id is not journaled; the row keeps it */
pub fn approval_block(
    conn: &Connection,
    row: &EventRow,
    approval_id: ApprovalId,
    tool_name: String,
    summary: String,
    can_allow_session: bool,
) -> Result<(), OpError> {
    let updated = conn.execute(
        "UPDATE approvals SET tool_name = ?2, summary = ?3, requested_at = ?4,
             status = 'pending', resolved_at = NULL, can_allow_session = ?7
         WHERE approval_id = ?1 AND run_id = ?5 AND command_id = ?6",
        params![
            approval_id.to_string(),
            tool_name,
            summary,
            row.at,
            row.run()?.to_string(),
            row.command()?.to_string(),
            can_allow_session,
        ],
    )?;

    one_approval(approval_id, updated)?;
    insert_block(
        conn,
        row.conversation_id,
        row.block(approval_block_id(approval_id), "approval"),
    )
}
