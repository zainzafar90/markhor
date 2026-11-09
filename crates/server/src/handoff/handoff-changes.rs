use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::journal::append::{to_i64, to_u64};
use crate::op_error::OpError;

/* a long file list stays a few lines */
const MAX_FILES: usize = 20;

pub struct ChangedFile {
    pub path: String,
    pub added: u64,
    pub deleted: u64,
}

pub struct Changes {
    pub files: Vec<ChangedFile>,
    pub total: usize,
}

/* the shown turns' end diffs after the session's last seen turn */
pub fn changed_files(
    conn: &Connection,
    chat: ConversationId,
    after_ordinal: u64,
) -> Result<Changes, OpError> {
    let mut statement = conn.prepare_cached(
        "SELECT path, added, deleted, COUNT(*) OVER () FROM (
             SELECT f.path AS path, SUM(f.added) AS added, SUM(f.deleted) AS deleted
             FROM checkpoint_files f
             WHERE f.conversation_id = ?1 AND f.run_id IN (
                 SELECT b.run_id FROM blocks b
                 WHERE b.conversation_id = ?1 AND b.ordinal > ?2 AND b.rewind_id IS NULL
                   AND b.run_id IS NOT NULL)
             GROUP BY f.path)
         ORDER BY path LIMIT ?3",
    )?;
    let rows = statement.query_map(
        params![chat.to_string(), to_i64(after_ordinal)?, MAX_FILES as i64],
        |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, i64>(3)?,
            ))
        },
    )?;
    let mut changes = Changes {
        files: Vec::new(),
        total: 0,
    };

    for row in rows {
        let (path, added, deleted, total) = row?;

        changes.total = usize::try_from(total).unwrap_or(0);
        changes.files.push(ChangedFile {
            path,
            added: to_u64(added)?,
            deleted: to_u64(deleted)?,
        });
    }

    Ok(changes)
}

pub fn changes_text(changes: &Changes) -> Option<String> {
    if changes.files.is_empty() {
        return None;
    }

    let mut lines: Vec<String> = changes
        .files
        .iter()
        .map(|file| format!("- {} (+{} -{})", file.path, file.added, file.deleted))
        .collect();

    if changes.total > changes.files.len() {
        lines.push(format!(
            "- … and {} more files",
            changes.total - changes.files.len()
        ));
    }

    Some(format!("Files changed:\n{}", lines.join("\n")))
}

/* none branch: a detached HEAD */
pub fn git_text(branch: Option<&str>, uncommitted: u32) -> String {
    let place = branch.map_or_else(
        || "detached HEAD".to_owned(),
        |name| format!("on branch {name}"),
    );
    let state = match uncommitted {
        0 => "no uncommitted changes".to_owned(),
        1 => "1 uncommitted file".to_owned(),
        count => format!("{count} uncommitted files"),
    };

    format!("Git: {place}, {state}.")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(path: &str, added: u64, deleted: u64) -> ChangedFile {
        ChangedFile {
            path: path.to_owned(),
            added,
            deleted,
        }
    }

    #[test]
    fn files_list_with_counts_and_say_how_many_more_were_cut() {
        let changes = Changes {
            files: vec![file("a.rs", 3, 1), file("b.rs", 0, 7)],
            total: 5,
        };

        assert_eq!(
            changes_text(&changes).as_deref(),
            Some("Files changed:\n- a.rs (+3 -1)\n- b.rs (+0 -7)\n- … and 3 more files")
        );
    }

    #[test]
    fn no_changed_files_is_no_text() {
        let none = Changes {
            files: Vec::new(),
            total: 0,
        };

        assert_eq!(changes_text(&none), None);
    }

    #[test]
    fn the_git_line_names_branch_or_detached_head_and_the_dirty_count() {
        assert_eq!(
            git_text(Some("main"), 0),
            "Git: on branch main, no uncommitted changes."
        );
        assert_eq!(
            git_text(None, 2),
            "Git: detached HEAD, 2 uncommitted files."
        );
    }
}
