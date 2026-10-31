use std::collections::HashSet;

use markhor_contract::checkpoint::CheckpointStatus;
use markhor_contract::ids::{ConversationId, ProjectId, RunId};
use markhor_contract::turn_diff::TurnUntil;
use rusqlite::{Connection, OptionalExtension, params};

use crate::checkpoint::enum_text::parse_enum;
use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::restore_rows::chat_cwd;
use crate::checkpoint::rows::chat_project;
use crate::checkpoint::untracked::SKIP_PATHS_KEPT;
use crate::op_error::OpError;

pub enum SpanEnd {
    Tree {
        tree: String,
        head: Option<String>,
        stands_in: bool,
    },
    Now,
}

/* the two trees a turn diff compares, read from stored rows */
pub struct Span {
    pub project: ProjectId,
    pub cwd: String,
    pub from_tree: String,
    pub from_head: Option<String>,
    pub end: SpanEnd,
    pub skipped: Vec<String>,
    pub skipped_total: u64,
}

struct Stored {
    id: i64,
    status: String,
    tree: Option<String>,
    head: Option<String>,
    standin: bool,
}

fn stored(
    conn: &Connection,
    chat: &str,
    run: RunId,
    kind: &str,
) -> Result<Option<Stored>, OpError> {
    Ok(conn
        .query_row(
            "SELECT checkpoint_id, status, tree_id, head, standin FROM checkpoints
             WHERE conversation_id = ?1 AND run_id = ?2 AND kind = ?3
               AND NOT EXISTS (SELECT 1 FROM blocks b JOIN command_states q ON q.command_id = b.command_id
                   WHERE q.run_id = ?2 AND b.rewind_id IS NOT NULL)",
            params![chat, run.to_string(), kind],
            |row| {
                Ok(Stored {
                    id: row.get(0)?,
                    status: row.get(1)?,
                    tree: row.get(2)?,
                    head: row.get(3)?,
                    standin: row.get(4)?,
                })
            },
        )
        .optional()?)
}

/* a side with no tree says why, in the words the pane shows */
fn tree_of(side: Stored, what: &str) -> Result<(String, Option<String>, bool), OpError> {
    let dropped = parse_enum::<CheckpointStatus>(&side.status)? == CheckpointStatus::Dropped;

    match side.tree {
        Some(tree) => Ok((tree, side.head, side.standin)),
        None if dropped => Err(checkpoint_unavailable("No longer kept")),
        None => Err(checkpoint_unavailable(&format!(
            "Changes not saved for this turn: {what} missing"
        ))),
    }
}

fn end_run(from: RunId, until: TurnUntil) -> Option<RunId> {
    match until {
        TurnUntil::End => Some(from),
        TurnUntil::Run { run_id } => Some(run_id),
        TurnUntil::Now => None,
    }
}

fn load_end(
    conn: &Connection,
    chat: &str,
    start_id: i64,
    run: RunId,
    running: &HashSet<RunId>,
) -> Result<SpanEnd, OpError> {
    let later = stored(conn, chat, run, "start")?
        .ok_or_else(|| OpError::not_found("no checkpoint for that turn"))?;

    if later.id < start_id {
        return Err(OpError::invalid("a turn range must run forward"));
    }

    let Some(end) = stored(conn, chat, run, "end")? else {
        if running.contains(&run) {
            return Err(OpError::invalid("that turn is still running; ask for now"));
        }

        return Err(checkpoint_unavailable(
            "Changes not saved for this turn: the turn never finished",
        ));
    };

    let (tree, head, stands_in) = tree_of(end, "end")?;

    Ok(SpanEnd::Tree {
        tree,
        head,
        stands_in,
    })
}

/* paths checkpoints skipped on either side; counted past the kept list */
fn skips(
    conn: &Connection,
    chat: &str,
    from: RunId,
    to: Option<RunId>,
) -> Result<(Vec<String>, u64), OpError> {
    let (start, ends, has_end) = (
        from.to_string(),
        to.unwrap_or(from).to_string(),
        to.is_some(),
    );

    let args = params![chat, start, ends, has_end];

    let wanted = "conversation_id = ?1 AND ((run_id = ?2 AND kind = 'start')
                  OR (?4 AND run_id = ?3 AND kind = 'end'))";
    let total: i64 = conn.query_row(
        &format!("SELECT COUNT(DISTINCT path) FROM checkpoint_skips WHERE {wanted}"),
        args,
        |row| row.get(0),
    )?;

    let mut list = conn.prepare_cached(&format!(
        "SELECT DISTINCT path FROM checkpoint_skips WHERE {wanted} ORDER BY path LIMIT {SKIP_PATHS_KEPT}"
    ))?;

    let paths = list
        .query_map(args, |row| row.get(0))?
        .collect::<Result<_, _>>()?;

    Ok((paths, u64::try_from(total).unwrap_or(0)))
}

pub fn load_span(
    conn: &Connection,
    chat: ConversationId,
    from: RunId,
    until: TurnUntil,
    running: &HashSet<RunId>,
) -> Result<Span, OpError> {
    let chat_text = chat.to_string();

    let start = stored(conn, &chat_text, from, "start")?
        .ok_or_else(|| OpError::not_found("no checkpoint for that turn"))?;

    let start_id = start.id;
    let (from_tree, from_head, _) = tree_of(start, "start")?;
    let to = end_run(from, until);

    let end = match to {
        Some(run) => load_end(conn, &chat_text, start_id, run, running)?,
        None => SpanEnd::Now,
    };

    let (skipped, skipped_total) = skips(conn, &chat_text, from, to)?;

    Ok(Span {
        project: chat_project(conn, chat)?
            .ok_or_else(|| checkpoint_unavailable("this chat has no project"))?,
        cwd: chat_cwd(conn, &chat_text)?,
        from_tree,
        from_head,
        end,
        skipped,
        skipped_total,
    })
}
