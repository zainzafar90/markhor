use std::collections::HashMap;

use markhor_contract::ids::{ConversationId, ProjectId, RunId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::restore_rows::chat_cwd;
use crate::checkpoint::rows::chat_project;
use crate::journal::append::now;
use crate::op_error::OpError;

/* where a chat's files live, and which project store holds them */
pub fn chat_place(conn: &Connection, chat: ConversationId) -> Result<(String, ProjectId), OpError> {
    let project = chat_project(conn, chat)?
        .ok_or_else(|| checkpoint_unavailable("this chat has no project"))?;

    Ok((chat_cwd(conn, &chat.to_string())?, project))
}

#[derive(Clone)]
pub struct RestoreRow {
    pub restore_id: String,
    pub conversation_id: ConversationId,
    pub state: String,
    pub safety_tree: String,
    pub root_cwd: Option<String>,
    pub safety_modes: HashMap<String, u32>,
    pub after_checkpoint: i64,
    pub paths: Vec<String>,
}

pub fn latest_checkpoint(conn: &Connection, chat: ConversationId) -> Result<i64, OpError> {
    Ok(conn.query_row(
        "SELECT COALESCE(MAX(checkpoint_id), 0) FROM checkpoints WHERE conversation_id = ?1",
        [chat.to_string()],
        |row| row.get(0),
    )?)
}

pub fn insert_restore(conn: &Connection, row: &RestoreRow, run: RunId) -> Result<(), OpError> {
    conn.execute(
        "INSERT INTO checkpoint_restores
            (restore_id, conversation_id, target_run_id, safety_tree, state, after_checkpoint, started_at, safety_modes, root_cwd)
         VALUES (?1, ?2, ?3, ?4, 'started', ?5, ?6, ?7, ?8)",
        params![
            row.restore_id,
            row.conversation_id.to_string(),
            run.to_string(),
            row.safety_tree,
            row.after_checkpoint,
            now(conn)?,
            serde_json::to_string(&row.safety_modes)?,
            row.root_cwd
        ],
    )?;

    let mut path = conn.prepare_cached(
        "INSERT INTO checkpoint_restore_paths (restore_id, path) VALUES (?1, ?2)",
    )?;

    for each in &row.paths {
        path.execute(params![row.restore_id, each])?;
    }

    Ok(())
}

pub fn settle_restore(
    conn: &Connection,
    restore_id: &str,
    state: &str,
    after_checkpoint: Option<i64>,
) -> Result<(), OpError> {
    conn.execute(
        "UPDATE checkpoint_restores SET state = ?2, finished_at = ?3,
            after_checkpoint = COALESCE(?4, after_checkpoint)
         WHERE restore_id = ?1",
        params![restore_id, state, now(conn)?, after_checkpoint],
    )?;

    Ok(())
}

/* restores in these states: pass None for every chat */
pub fn restores_in(
    conn: &Connection,
    state: &str,
    restore_id: Option<&str>,
) -> Result<Vec<RestoreRow>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT restore_id, conversation_id, state, safety_tree, after_checkpoint
         FROM checkpoint_restores WHERE state = ?1 AND (?2 IS NULL OR restore_id = ?2)",
    )?;
    let heads: Vec<(String, String, String, String, i64)> = statement
        .query_map(params![state, restore_id], |row| {
            Ok((
                row.get(0)?,
                row.get(1)?,
                row.get(2)?,
                row.get(3)?,
                row.get(4)?,
            ))
        })?
        .collect::<Result<_, _>>()?;
    let mut rows = Vec::new();

    for (restore_id, chat, state, safety_tree, after_checkpoint) in heads {
        rows.push(RestoreRow {
            root_cwd: conn.query_row(
                "SELECT root_cwd FROM checkpoint_restores WHERE restore_id = ?1",
                [&restore_id],
                |row| row.get(0),
            )?,
            safety_modes: serde_json::from_str(&conn.query_row(
                "SELECT safety_modes FROM checkpoint_restores WHERE restore_id = ?1",
                [&restore_id],
                |row| row.get::<_, String>(0),
            )?)?,
            paths: restore_paths(conn, &restore_id)?,
            conversation_id: ConversationId(crate::command::receipt::parse_uuid(&chat)?),
            restore_id,
            state,
            safety_tree,
            after_checkpoint,
        });
    }

    Ok(rows)
}

/* any state: the row a resend or an undo names */
pub fn find_restore(conn: &Connection, restore_id: &str) -> Result<Option<RestoreRow>, OpError> {
    let state: Option<String> = conn
        .query_row(
            "SELECT state FROM checkpoint_restores WHERE restore_id = ?1",
            [restore_id],
            |row| row.get(0),
        )
        .optional()?;

    match state {
        None => Ok(None),
        Some(state) => Ok(restores_in(conn, &state, Some(restore_id))?.pop()),
    }
}

fn restore_paths(conn: &Connection, restore_id: &str) -> Result<Vec<String>, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT path FROM checkpoint_restore_paths WHERE restore_id = ?1 ORDER BY path",
    )?;

    Ok(statement
        .query_map([restore_id], |row| row.get(0))?
        .collect::<Result<_, _>>()?)
}
