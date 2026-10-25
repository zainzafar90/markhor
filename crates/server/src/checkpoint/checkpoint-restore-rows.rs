use rusqlite::{Connection, OptionalExtension, params};
use zenro_contract::ids::{ConversationId, ProjectId, RunId};
use zenro_contract::reply::ErrorCode;

use crate::checkpoint::rows::chat_project;
use crate::journal::append::now;
use crate::op_error::OpError;

/* what the rewound turns changed, read in one go */
#[derive(Debug)]
pub struct TurnRange {
    pub cwd: String,
    pub project: ProjectId,
    pub target_tree: String,
    pub last_end_tree: String,
    pub paths: Vec<String>,
    pub skipped: Vec<String>,
}

fn gone(message: &str) -> OpError {
    OpError::rejected(ErrorCode::CheckpointUnavailable, message)
}

/* every turn from this one on must have saved both ends */
pub fn load_range(
    conn: &Connection,
    chat: ConversationId,
    run: RunId,
) -> Result<TurnRange, OpError> {
    let chat_text = chat.to_string();
    let start: Option<(i64, Option<String>, String)> = conn
        .query_row(
            "SELECT checkpoint_id, tree_id, status FROM checkpoints
             WHERE conversation_id = ?1 AND run_id = ?2 AND kind = 'start'",
            params![chat_text, run.to_string()],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .optional()?;
    let Some((first, tree, status)) = start else {
        return Err(OpError::not_found("no checkpoint for that turn"));
    };
    let Some(target_tree) = tree else {
        let why = if status == "dropped" {
            "Files for this turn are no longer kept"
        } else {
            "Files for this turn were not saved"
        };

        return Err(gone(why));
    };
    let mut runs = conn.prepare_cached(
        "SELECT run_id FROM checkpoints
         WHERE conversation_id = ?1 AND kind = 'start' AND checkpoint_id >= ?2
         ORDER BY checkpoint_id",
    )?;
    let runs: Vec<String> = runs
        .query_map(params![chat_text, first], |row| row.get(0))?
        .collect::<Result<_, _>>()?;
    let mut paths = Vec::new();
    let mut skipped = Vec::new();
    let mut last_end_tree = String::new();

    for run in &runs {
        last_end_tree = turn_files(conn, run, &mut paths, &mut skipped)?;
    }

    paths.sort();
    paths.dedup();
    skipped.sort();
    skipped.dedup();

    Ok(TurnRange {
        cwd: chat_cwd(conn, &chat_text)?,
        project: chat_project(conn, chat)?.ok_or_else(|| gone("this chat has no project"))?,
        target_tree,
        last_end_tree,
        paths,
        skipped,
    })
}

/* the end tree of one turn; adds its touched and skipped paths */
fn turn_files(
    conn: &Connection,
    run: &str,
    paths: &mut Vec<String>,
    skipped: &mut Vec<String>,
) -> Result<String, OpError> {
    let sides: Vec<(String, Option<String>, String, i64)> = conn
        .prepare_cached("SELECT kind, tree_id, status, files FROM checkpoints WHERE run_id = ?1")?
        .query_map([run], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })?
        .collect::<Result<_, _>>()?;
    let saved = |kind: &str| {
        sides
            .iter()
            .find(|side| side.0 == kind && side.1.is_some() && side.2 != "dropped")
    };
    let (Some(_), Some(end)) = (saved("start"), saved("end")) else {
        return Err(gone(
            "a later turn did not save its files, so this cannot be restored safely",
        ));
    };
    let kept: i64 = conn.query_row(
        "SELECT COUNT(*) FROM checkpoint_files WHERE run_id = ?1",
        [run],
        |row| row.get(0),
    )?;

    if kept != end.3 {
        return Err(gone(
            "a later turn changed too many files to restore safely",
        ));
    }

    let mut touched = conn.prepare_cached(
        "SELECT path FROM checkpoint_files WHERE run_id = ?1
         UNION SELECT from_path FROM checkpoint_files WHERE run_id = ?1 AND from_path IS NOT NULL",
    )?;

    for path in touched.query_map([run], |row| row.get::<_, String>(0))? {
        paths.push(path?);
    }

    let mut left = conn.prepare_cached("SELECT path FROM checkpoint_skips WHERE run_id = ?1")?;

    for path in left.query_map([run], |row| row.get::<_, String>(0))? {
        skipped.push(path?);
    }

    end.1
        .clone()
        .ok_or_else(|| gone("a later turn has no end tree"))
}

fn chat_cwd(conn: &Connection, chat: &str) -> Result<String, OpError> {
    Ok(conn.query_row(
        "SELECT cwd FROM conversations WHERE conversation_id = ?1",
        [chat],
        |row| row.get(0),
    )?)
}

/* where a chat's files live, and which project store holds them */
pub fn chat_place(conn: &Connection, chat: ConversationId) -> Result<(String, ProjectId), OpError> {
    let project = chat_project(conn, chat)?.ok_or_else(|| gone("this chat has no project"))?;

    Ok((chat_cwd(conn, &chat.to_string())?, project))
}

pub struct RestoreRow {
    pub restore_id: String,
    pub conversation_id: ConversationId,
    pub state: String,
    pub safety_tree: String,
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
            (restore_id, conversation_id, target_run_id, safety_tree, state, after_checkpoint, started_at)
         VALUES (?1, ?2, ?3, ?4, 'started', ?5, ?6)",
        params![
            row.restore_id,
            row.conversation_id.to_string(),
            run.to_string(),
            row.safety_tree,
            row.after_checkpoint,
            now(conn)?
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
