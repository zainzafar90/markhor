use markhor_contract::ids::{ConversationId, ProjectId, RunId};
use rusqlite::{Connection, OptionalExtension, params};

use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::restore_names::Names;
use crate::checkpoint::rows::chat_project;
use crate::op_error::OpError;

#[derive(Debug, Clone)]
pub struct TurnRange {
    pub cwd: String,
    pub project: ProjectId,
    pub target_tree: String,
    pub last_end_tree: String,
    pub paths: Vec<String>,
    pub names: Names,
    pub skipped: Vec<String>,
    pub legacy: bool,
}

/* every later turn must have saved both ends */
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

        return Err(checkpoint_unavailable(why));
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
    let mut names = Names::default();
    let mut skipped = Vec::new();
    let mut last_end_tree = String::new();

    for run in &runs {
        last_end_tree = turn_files(conn, run, (&mut paths, &mut names), &mut skipped)?;
    }

    paths.sort();
    paths.dedup();
    skipped.sort();
    skipped.dedup();

    let cwd = chat_cwd(conn, &chat_text)?;

    let (moved, legacy): (bool, bool) = conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM checkpoints WHERE conversation_id = ?1 AND checkpoint_id >= ?2
             AND scope_cwd IS NOT NULL AND scope_cwd <> ?3),
            EXISTS (SELECT 1 FROM checkpoints WHERE conversation_id = ?1 AND checkpoint_id >= ?2
             AND tree_id IS NOT NULL AND scope_cwd IS NULL)",
        params![chat_text, first, cwd],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )?;

    if moved {
        return Err(checkpoint_unavailable(
            "the saved files belong to another folder",
        ));
    }

    Ok(TurnRange {
        cwd,
        legacy,
        project: chat_project(conn, chat)?
            .ok_or_else(|| checkpoint_unavailable("this chat has no project"))?,
        target_tree,
        last_end_tree,
        paths,
        names,
        skipped,
    })
}

fn turn_files(
    conn: &Connection,
    run: &str,
    (paths, names): (&mut Vec<String>, &mut Names),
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
        return Err(checkpoint_unavailable(
            "a later turn did not save its files, so this cannot be restored safely",
        ));
    };

    let kept: i64 = conn.query_row(
        "SELECT COUNT(*) FROM checkpoint_files WHERE run_id = ?1",
        [run],
        |row| row.get(0),
    )?;

    if kept != end.3 {
        return Err(checkpoint_unavailable(
            "a later turn changed too many files to restore safely",
        ));
    }

    let uncertain: bool = conn.query_row(
        "SELECT (SELECT COALESCE(SUM(skipped), 0) FROM checkpoints WHERE run_id = ?1)
                   > (SELECT COUNT(*) FROM checkpoint_skips WHERE run_id = ?1)
             OR EXISTS (SELECT 1 FROM checkpoint_skips WHERE run_id = ?1
                 AND (why = 'bad_name' OR path = '(all untracked files)/'))",
        [run],
        |row| row.get(0),
    )?;

    if uncertain {
        return Err(checkpoint_unavailable(
            "some skipped paths are unknown, so this cannot be restored safely",
        ));
    }

    let mut touched = conn.prepare_cached(
        "SELECT path, path_bytes FROM checkpoint_files WHERE run_id = ?1
         UNION SELECT from_path, from_path_bytes FROM checkpoint_files
             WHERE run_id = ?1 AND from_path IS NOT NULL",
    )?;

    for row in touched.query_map([run], |row| {
        Ok((row.get::<_, String>(0)?, row.get::<_, Option<Vec<u8>>>(1)?))
    })? {
        let (path, bytes) = row?;

        names
            .note(&path, bytes)
            .map_err(|why| checkpoint_unavailable(&why))?;
        paths.push(path);
    }

    let mut left = conn.prepare_cached("SELECT path FROM checkpoint_skips WHERE run_id = ?1")?;

    for path in left.query_map([run], |row| row.get::<_, String>(0))? {
        skipped.push(path?);
    }

    end.1
        .clone()
        .ok_or_else(|| checkpoint_unavailable("a later turn has no end tree"))
}

pub fn chat_cwd(conn: &Connection, chat: &str) -> Result<String, OpError> {
    Ok(conn.query_row(
        "SELECT cwd FROM conversations WHERE conversation_id = ?1",
        [chat],
        |row| row.get(0),
    )?)
}
