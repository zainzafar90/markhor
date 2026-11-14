use markhor_contract::block::tool_block_id;
use markhor_contract::event_tool::{ToolCallFacts, ToolResultFacts};
use markhor_contract::ids::{BlobId, ConversationId};
use markhor_contract::tool_facts::tool_facts;
use rusqlite::{Connection, params};

use crate::attachment::tool_image::{KeptImage, insert_rows};
use crate::history::block_facts::{facts_column, set_tool_exit};
use crate::history::block_tool_call::{ToolCallFields, set_tool_call};
use crate::history::block_tool_images::set_tool_images;
use crate::history::block_write::{BlockRow, ToolOutput, insert_block, set_tool_output};
use crate::op_error::OpError;
use crate::run::step_scope::StepScope;
use crate::run::tools::preview;

pub struct ToolResultRow<'a> {
    pub tool_id: String,
    pub is_error: bool,
    pub output: String,
    pub exit_code: Option<i32>,
    pub kept: &'a [KeptImage],
}

/* the block only; the caller journals */
pub fn write_tool_call(
    conn: &Connection,
    scope: &StepScope,
    tool_id: String,
    name: String,
    input: String,
) -> Result<ToolCallFacts, OpError> {
    let facts = tool_facts(&name, &input);
    let (input_preview, overflow) = preview(&input);
    let input_preview = input_preview.to_owned();
    let block_id = tool_block_id(scope.run_id, &tool_id);
    let input_blob_id = store_blob_if(conn, scope.conversation_id, overflow, &input)?;
    let tool_facts = facts_column(&facts)?;
    let call = ToolCallFields {
        name: &name,
        input_preview: &input_preview,
        input_blob_id: input_blob_id.as_ref(),
        tool_facts: tool_facts.as_deref(),
    };

    /* a later call replaces the first */
    if !set_tool_call(conn, &block_id, &call)? {
        let row = BlockRow {
            block_id: block_id.0,
            command_id: scope.command_id,
            run_id: Some(scope.run_id),
            kind: "tool",
            tool_id: Some(tool_id.clone()),
            name: Some(name.clone()),
            input_preview: Some(input_preview.clone()),
            input_blob_id: input_blob_id.clone(),
            tool_facts,
            ..BlockRow::default()
        };

        insert_block(conn, scope.conversation_id, row)?;
    }

    Ok(ToolCallFacts {
        tool_id,
        name,
        input_preview,
        input_blob_id,
        facts,
    })
}

/* the block and its images; the caller journals */
pub fn write_tool_result(
    conn: &Connection,
    scope: &StepScope,
    result: ToolResultRow,
) -> Result<ToolResultFacts, OpError> {
    let (output_preview, overflow) = preview(&result.output);
    let output_preview = output_preview.to_owned();
    let blob_id = store_blob_if(conn, scope.conversation_id, overflow, &result.output)?;
    let block_id = tool_block_id(scope.run_id, &result.tool_id).0;
    let row = BlockRow {
        block_id: block_id.clone(),
        command_id: scope.command_id,
        run_id: Some(scope.run_id),
        kind: "tool",
        tool_id: Some(result.tool_id.clone()),
        name: Some(String::new()),
        ..BlockRow::default()
    };
    let tool_output = ToolOutput {
        is_error: result.is_error,
        output_preview: output_preview.clone(),
        blob_id: blob_id.clone(),
    };

    set_tool_output(conn, scope.conversation_id, row, tool_output)?;

    let images = insert_rows(conn, scope.conversation_id, &block_id, result.kept)?;

    set_tool_images(conn, &block_id, &images)?;

    if let Some(code) = result.exit_code {
        set_tool_exit(conn, &block_id, code)?;
    }

    Ok(ToolResultFacts {
        tool_id: result.tool_id,
        is_error: result.is_error,
        output_preview,
        blob_id,
        exit_code: result.exit_code,
        images,
    })
}

fn store_blob_if(
    conn: &Connection,
    conversation_id: ConversationId,
    overflow: bool,
    content: &str,
) -> Result<Option<BlobId>, OpError> {
    if !overflow {
        return Ok(None);
    }

    let blob_id = BlobId(uuid::Uuid::now_v7().to_string());

    conn.execute(
        "INSERT INTO blobs (blob_id, conversation_id, content) VALUES (?1, ?2, ?3)",
        params![blob_id.0, conversation_id.to_string(), content],
    )?;

    Ok(Some(blob_id))
}
