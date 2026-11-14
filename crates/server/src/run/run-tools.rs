use markhor_contract::block::tool_block_id;
use markhor_contract::event::Event;
use markhor_contract::event_tool::{ToolCallFacts, ToolResultFacts};
use markhor_contract::ids::{BlobId, BlockId};
use markhor_contract::tool_facts::tool_facts;
use rusqlite::{Connection, params};

use crate::attachment::tool_image::{KeptImage, insert_rows};
use crate::history::block_facts::{facts_column, set_tool_exit};
use crate::history::block_tool_call::{ToolCallFields, set_tool_call};
use crate::history::block_tool_images::set_tool_images;
use crate::history::block_write::{
    BlockRow, ToolOutput, block_exists, insert_block, set_tool_output,
};
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::todo::record::{todo_on_call, todo_on_result};

pub const PREVIEW_LIMIT: usize = 4 * 1024;

/* longest prefix within limit, on char boundary */
pub fn preview(text: &str) -> (&str, bool) {
    if text.len() <= PREVIEW_LIMIT {
        return (text, false);
    }

    let mut end = PREVIEW_LIMIT;

    while !text.is_char_boundary(end) {
        end -= 1;
    }

    (&text[..end], true)
}

pub fn record_tool_call(
    conn: &Connection,
    scope: &RunScope,
    tool_id: String,
    name: String,
    input: String,
) -> Result<(), OpError> {
    let at = now(conn)?;
    let facts = tool_facts(&name, &input);
    let (input_preview, overflow) = preview(&input);
    let input_preview = input_preview.to_owned();
    let block_id = tool_block_id(scope.run_id, &tool_id);

    let input_blob_id = store_blob_if(conn, scope, overflow, &input)?;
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
            command_id: Some(scope.command_id),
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

    todo_on_call(conn, scope, &name, &input)?;

    let event = Event::RunToolCall(ToolCallFacts {
        tool_id,
        name,
        input_preview,
        input_blob_id,
        facts,
    });

    scope.journal(conn, &at, event)
}

/* update for an uncalled tool is dropped */
pub fn record_tool_update(
    conn: &Connection,
    scope: &RunScope,
    tool_id: String,
    name: String,
    input: String,
) -> Result<(), OpError> {
    if !block_exists(conn, &tool_block_id(scope.run_id, &tool_id))? {
        tracing::warn!(run_id = %scope.run_id, "update for an unknown tool ignored");

        return Ok(());
    }

    record_tool_call(conn, scope, tool_id, name, input)
}

pub fn record_tool_result(
    conn: &Connection,
    scope: &RunScope,
    tool_id: String,
    is_error: bool,
    output: String,
    exit_code: Option<i32>,
    kept: &[KeptImage],
) -> Result<(), OpError> {
    let at = now(conn)?;
    let (output_preview, overflow) = preview(&output);
    let output_preview = output_preview.to_owned();
    let blob_id = store_blob_if(conn, scope, overflow, &output)?;
    let block_id: BlockId = tool_block_id(scope.run_id, &tool_id);

    let row = BlockRow {
        block_id: block_id.0.clone(),
        command_id: Some(scope.command_id),
        run_id: Some(scope.run_id),
        kind: "tool",
        tool_id: Some(tool_id.clone()),
        name: Some(String::new()),
        ..BlockRow::default()
    };

    let tool_output = ToolOutput {
        is_error,
        output_preview: output_preview.clone(),
        blob_id: blob_id.clone(),
    };

    set_tool_output(conn, scope.conversation_id, row, tool_output)?;

    let images = insert_rows(conn, scope.conversation_id, &block_id.0, kept)?;

    set_tool_images(conn, &block_id.0, &images)?;

    if let Some(code) = exit_code {
        set_tool_exit(conn, &tool_block_id(scope.run_id, &tool_id).0, code)?;
    }

    todo_on_result(conn, scope, &tool_id, is_error, &output)?;

    let event = Event::RunToolResult(ToolResultFacts {
        tool_id,
        is_error,
        output_preview,
        blob_id,
        exit_code,
        images,
    });

    scope.journal(conn, &at, event)
}

fn store_blob_if(
    conn: &Connection,
    scope: &RunScope,
    overflow: bool,
    content: &str,
) -> Result<Option<BlobId>, OpError> {
    if !overflow {
        return Ok(None);
    }

    let blob_id = BlobId(uuid::Uuid::now_v7().to_string());

    conn.execute(
        "INSERT INTO blobs (blob_id, conversation_id, content) VALUES (?1, ?2, ?3)",
        params![blob_id.0, scope.conversation_id.to_string(), content],
    )?;

    Ok(Some(blob_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_text_is_its_own_preview() {
        assert_eq!(preview("abc"), ("abc", false));
    }

    #[test]
    fn long_text_is_cut_on_a_char_boundary() {
        let text = "é".repeat(PREVIEW_LIMIT);
        let (cut, overflow) = preview(&text);

        assert!(overflow);
        assert!(cut.len() <= PREVIEW_LIMIT);
        assert!(cut.len() > PREVIEW_LIMIT - 2);
        assert!(text.starts_with(cut));
    }
}
