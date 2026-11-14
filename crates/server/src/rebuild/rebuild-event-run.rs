use markhor_contract::block::tool_block_id;
use markhor_contract::event::Event;
use markhor_contract::event_tool::ToolCallFacts;
use markhor_contract::tool_facts::{ToolFacts, tool_facts};
use rusqlite::{Connection, OptionalExtension, params};

use crate::handoff::start::project_run_settled;
use crate::history::block_facts::set_tool_exit;
use crate::history::block_tool_images::set_tool_images;
use crate::op_error::OpError;
use crate::queue::pause_owner::set_last_run_end;
use crate::rebuild::blocks::{
    EventRow, approval_block, end_block, notice_block, text_block, tool_result_block,
};
use crate::rebuild::commands::ended_status;
use crate::rebuild::questions::{answer_question, question_block};
use crate::rebuild::state::{resolve_approval, set_command};
use crate::rebuild::tool_call::tool_call_block;

/* the blob holds the uncut input */
fn legacy_facts(conn: &Connection, call: &ToolCallFacts) -> Result<ToolFacts, OpError> {
    let mut full: Option<String> = None;

    if let Some(blob) = &call.input_blob_id {
        full = conn
            .query_row(
                "SELECT content FROM blobs WHERE blob_id = ?1",
                params![blob.0],
                |row| row.get(0),
            )
            .optional()?;
    }

    Ok(tool_facts(
        &call.name,
        full.as_deref().unwrap_or(&call.input_preview),
    ))
}

/* the blocks a run writes while it streams */
pub fn replay_run_event(conn: &Connection, row: &EventRow, event: Event) -> Result<(), OpError> {
    match event {
        Event::RunText { block_id, text } => {
            text_block(conn, row, block_id, "assistant_text", &text)
        }
        Event::RunReasoning { block_id, text } => {
            text_block(conn, row, block_id, "reasoning", &text)
        }
        Event::RunToolCall(call) => {
            /* journals from before facts have none */
            let facts = match call.facts.is_default() {
                true => legacy_facts(conn, &call)?,
                false => call.facts,
            };

            tool_call_block(
                conn,
                row,
                call.tool_id,
                call.name,
                call.input_preview,
                call.input_blob_id,
                facts,
            )
        }
        Event::RunToolResult(result) => {
            let block_id = tool_block_id(row.run()?, &result.tool_id).0;

            tool_result_block(
                conn,
                row,
                result.tool_id,
                result.is_error,
                result.output_preview,
                result.blob_id,
            )?;

            set_tool_images(conn, &block_id, &result.images)?;

            match result.exit_code {
                Some(code) => set_tool_exit(conn, &block_id, code),
                None => Ok(()),
            }
        }
        Event::RunEnded {
            status,
            error,
            reason,
            ..
        } => {
            set_command(conn, row, ended_status(status), None)?;
            end_block(conn, row, status, error, reason)?;
            set_last_run_end(conn, row.conversation_id, row.seq)?;

            project_run_settled(conn, row.conversation_id, row.run()?, row.command()?)
        }
        Event::RunNotice {
            block_id,
            kind,
            text,
        } => notice_block(conn, row, block_id, kind, text),
        Event::RunApprovalRequested {
            approval_id,
            tool_name,
            summary,
            can_allow_session,
            origin,
        } => approval_block(
            conn,
            row,
            approval_id,
            tool_name,
            summary,
            can_allow_session,
            origin,
        ),
        Event::RunApprovalResolved {
            approval_id,
            status,
        } => resolve_approval(conn, row, approval_id, status),
        Event::RunQuestionAsked {
            question_id,
            questions,
        } => question_block(conn, row, question_id, questions),
        Event::RunQuestionAnswered {
            question_id,
            status,
            answers,
        } => answer_question(conn, row, question_id, status, answers),
        other => Err(OpError::Persistence(format!(
            "run replay was handed {other:?}"
        ))),
    }
}
