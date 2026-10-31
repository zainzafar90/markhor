use std::path::Path;

use markhor_contract::worktree::{Worktree, WorktreeKind};
use rusqlite::Connection;

use crate::op_error::OpError;

pub fn open_dependent(conn: &Connection, worktree: &Worktree) -> Result<bool, OpError> {
    if worktree.kind != WorktreeKind::Folder {
        return Ok(false);
    }

    let mut statement = conn.prepare_cached(
        "SELECT cwd FROM conversations WHERE conversation_id <> ?1 AND archived_at IS NULL",
    )?;
    let folders = statement.query_map([worktree.conversation_id.to_string()], |row| {
        row.get::<_, String>(0)
    })?;

    for folder in folders {
        if Path::new(&folder?).starts_with(&worktree.path) {
            return Ok(true);
        }
    }

    Ok(false)
}
