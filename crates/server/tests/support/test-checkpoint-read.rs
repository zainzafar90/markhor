use std::path::Path;

use markhor_contract::ids::RunId;
use rusqlite::Connection;
use sha2::{Digest, Sha256};

use crate::support::recovery::database;

pub struct Row {
    pub run_id: String,
    pub kind: String,
    pub status: String,
    pub reason: Option<String>,
    pub skipped: i64,
    pub files: i64,
}

pub fn latest_start(dir: &Path) -> RunId {
    let text: String = database(dir)
        .query_row(
            "SELECT run_id FROM checkpoints WHERE kind = 'start' ORDER BY checkpoint_id DESC LIMIT 1",
            [],
            |row| row.get(0),
        )
        .unwrap();

    RunId(text.parse().unwrap())
}

pub fn user_block_of(dir: &Path, run: RunId) -> String {
    database(dir)
        .query_row(
            "SELECT b.block_id FROM blocks b
             JOIN command_states q ON q.command_id = b.command_id
             WHERE q.run_id = ?1 AND b.kind = 'user_text'",
            [run.to_string()],
            |row| row.get(0),
        )
        .unwrap()
}

pub fn rows(dir: &Path) -> Vec<Row> {
    let conn = database(dir);
    let mut statement = conn
        .prepare(
            "SELECT run_id, kind, status, reason, skipped, files FROM checkpoints
             ORDER BY checkpoint_id",
        )
        .unwrap();

    statement
        .query_map([], |row| {
            Ok(Row {
                run_id: row.get(0)?,
                kind: row.get(1)?,
                status: row.get(2)?,
                reason: row.get(3)?,
                skipped: row.get(4)?,
                files: row.get(5)?,
            })
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

pub fn row_of(dir: &Path, run: RunId, kind: &str) -> Row {
    rows(dir)
        .into_iter()
        .find(|row| row.run_id == run.to_string() && row.kind == kind)
        .unwrap_or_else(|| panic!("no {kind} checkpoint for {run}"))
}

pub fn summary_of(dir: &Path, run: RunId) -> Vec<(String, String, i64, i64)> {
    let conn: Connection = database(dir);
    let mut statement = conn
        .prepare(
            "SELECT path, kind, added, deleted FROM checkpoint_files WHERE run_id = ?1
             ORDER BY path",
        )
        .unwrap();

    statement
        .query_map([run.to_string()], |row| {
            Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
        })
        .unwrap()
        .map(Result::unwrap)
        .collect()
}

/* every byte under a folder, so any write shows */
pub fn digest(dir: &Path) -> String {
    let mut hasher = Sha256::new();

    feed(dir, dir, &mut hasher);

    format!("{:x}", hasher.finalize())
}

fn feed(root: &Path, dir: &Path, hasher: &mut Sha256) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .collect();

    entries.sort();

    for path in entries {
        hasher.update(
            path.strip_prefix(root)
                .unwrap()
                .to_string_lossy()
                .as_bytes(),
        );

        if path.is_dir() {
            feed(root, &path, hasher);
        } else {
            hasher.update(std::fs::read(&path).unwrap());
        }
    }
}
