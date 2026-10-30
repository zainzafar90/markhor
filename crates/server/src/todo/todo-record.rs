use markhor_contract::block::tool_block_id;
use markhor_contract::event::Event;
use markhor_contract::ids::ConversationId;
use markhor_contract::todo_list::{TodoItem, TodoSnapshot};
use rusqlite::{Connection, OptionalExtension, params};

use crate::journal::append::{NewEvent, append, now};
use crate::op_error::OpError;
use crate::run::record::RunScope;
use crate::todo::parse::{TodoTool, snapshot, todo_tool};
use crate::todo::tasks::{task_created, task_listed, task_updated};

/* snapshots apply on the call, with the full input */
pub fn todo_on_call(
    conn: &Connection,
    scope: &RunScope,
    name: &str,
    input: &str,
) -> Result<(), OpError> {
    if todo_tool(name) != Some(TodoTool::Snapshot) {
        return Ok(());
    }

    let Some(items) = snapshot(input) else {
        tracing::warn!(
            tool = name,
            bytes = input.len(),
            "agent to-do list did not parse"
        );
        return Ok(());
    };

    save_if_changed(conn, scope, items)
}

/* task tools apply once the agent confirms them */
pub fn todo_on_result(
    conn: &Connection,
    scope: &RunScope,
    tool_id: &str,
    is_error: bool,
    output: &str,
) -> Result<(), OpError> {
    if is_error {
        return Ok(());
    }

    let Some((name, input)) = tool_input(conn, scope, tool_id)? else {
        return Ok(());
    };
    let current = || current_items(conn, scope.conversation_id);
    let items = match todo_tool(&name) {
        Some(TodoTool::TaskCreate) => task_created(&input, output, &current()?),
        Some(TodoTool::TaskUpdate) => task_updated(&input, output, &current()?),
        Some(TodoTool::TaskList) => task_listed(output),
        Some(TodoTool::Snapshot) | None => return Ok(()),
    };

    match items {
        Some(items) => save_if_changed(conn, scope, items),
        None => Ok(()),
    }
}

/* the stored call; the blob holds input past 4 KiB */
fn tool_input(
    conn: &Connection,
    scope: &RunScope,
    tool_id: &str,
) -> Result<Option<(String, String)>, OpError> {
    let block_id = tool_block_id(scope.run_id, tool_id);
    let row = conn
        .query_row(
            "SELECT b.name, COALESCE(o.content, b.input_preview) FROM blocks b
             LEFT JOIN blobs o ON o.blob_id = b.input_blob_id
             WHERE b.block_id = ?1",
            params![block_id.0],
            |row| Ok((row.get::<_, String>(0)?, row.get::<_, String>(1)?)),
        )
        .optional()?;

    Ok(row.filter(|(name, _)| todo_tool(name).is_some()))
}

pub fn current_items(
    conn: &Connection,
    conversation_id: ConversationId,
) -> Result<Vec<TodoItem>, OpError> {
    let stored: Option<String> = conn
        .query_row(
            "SELECT items FROM todo_lists WHERE conversation_id = ?1",
            params![conversation_id.to_string()],
            |row| row.get(0),
        )
        .optional()?;

    match stored {
        Some(text) => Ok(serde_json::from_str(&text)?),
        None => Ok(Vec::new()),
    }
}

fn save_if_changed(
    conn: &Connection,
    scope: &RunScope,
    items: Vec<TodoItem>,
) -> Result<(), OpError> {
    if current_items(conn, scope.conversation_id)? == items {
        return Ok(());
    }

    let event = NewEvent {
        conversation_id: scope.conversation_id,
        run_id: Some(scope.run_id),
        command_id: Some(scope.command_id),
        event: Event::RunTodos(TodoSnapshot {
            items: items.clone(),
        }),
    };
    let envelope = append(conn, scope.meta, &now(conn)?, event)?;

    store_items(conn, scope.conversation_id, &items, envelope.seq)
}

/* the projection; replay calls it too */
pub fn store_items(
    conn: &Connection,
    conversation_id: ConversationId,
    items: &[TodoItem],
    seq: u64,
) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO todo_lists (conversation_id, items, seq) VALUES (?1, ?2, ?3)
         ON CONFLICT (conversation_id) DO UPDATE SET items = excluded.items, seq = excluded.seq",
        params![
            conversation_id.to_string(),
            serde_json::to_string(items)?,
            i64::try_from(seq).map_err(|_| OpError::Persistence("seq overflow".to_owned()))?
        ],
    )?;

    Ok(())
}
