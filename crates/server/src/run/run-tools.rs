use markhor_contract::block::tool_block_id;
use markhor_contract::event::Event;
use rusqlite::Connection;

use crate::attachment::tool_image::KeptImage;
use crate::history::block_write::block_exists;
use crate::journal::append::now;
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::run::tool_rows::{ToolResultRow, write_tool_call, write_tool_result};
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
    let call = write_tool_call(conn, &scope.into(), tool_id, name, input.clone())?;

    todo_on_call(conn, scope, &call.name, &input)?;
    scope.journal(conn, &at, Event::RunToolCall(call))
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
    let row = ToolResultRow {
        tool_id: tool_id.clone(),
        is_error,
        output: output.clone(),
        exit_code,
        kept,
    };
    let result = write_tool_result(conn, &scope.into(), row)?;

    todo_on_result(conn, scope, &tool_id, is_error, &output)?;
    scope.journal(conn, &at, Event::RunToolResult(result))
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
