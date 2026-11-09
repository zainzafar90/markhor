use std::collections::HashSet;

use markhor_contract::checkpoint::{CheckpointReason, CheckpointStatus};
use markhor_contract::ids::{ConversationId, RunId};
use markhor_contract::turn_diff::{HeadMove, TurnSummary};
use rusqlite::{Connection, Row};

use crate::checkpoint::enum_text::{optional_enum, parse_enum};
use crate::checkpoint::turn_state::{Side, turn_state};
use crate::command::receipt::parse_uuid;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::timeline::preview::preview_line;

const PROMPT_CHARS: usize = 120;

/* one pass over rows; prompt from user block */
const TURNS_SQL: &str =
    "SELECT s.run_id AS run, s.status AS start_status, s.reason AS start_reason,
        s.tree_id AS start_tree, s.head AS start_head, s.skipped AS start_skipped,
        e.status AS end_status, e.reason AS end_reason, e.tree_id AS end_tree,
        e.head AS end_head, e.skipped AS end_skipped, e.files AS end_files,
        e.added AS end_added, e.deleted AS end_deleted, e.standin AS end_standin,
        substr(b.text, 1, 1000) AS prompt
    FROM checkpoints s
    LEFT JOIN checkpoints e ON e.run_id = s.run_id AND e.kind = 'end'
    LEFT JOIN run_dispatches d ON d.run_id = s.run_id
    LEFT JOIN blocks b ON b.block_id = 'cmd:' || d.command_id
    WHERE s.conversation_id = ?1 AND s.kind = 'start' AND b.rewind_id IS NULL
    ORDER BY s.checkpoint_id";

struct Counts {
    files: i64,
    added: i64,
    deleted: i64,
    end_skipped: i64,
    start_skipped: i64,
}

struct Raw {
    run: String,
    start: Side,
    start_head: Option<String>,
    end: Option<(Side, Option<String>)>,
    counts: Counts,
    prompt: Option<String>,
}

/* absent end leaves NULL columns, read as zero */
fn count(row: &Row<'_>, column: &str) -> rusqlite::Result<i64> {
    Ok(row.get::<_, Option<i64>>(column)?.unwrap_or(0))
}

fn read_raw(row: &Row<'_>) -> Result<Result<Raw, OpError>, rusqlite::Error> {
    let start = (
        row.get("start_status")?,
        row.get("start_reason")?,
        row.get::<_, Option<String>>("start_tree")?,
    );

    let end_status: Option<String> = row.get("end_status")?;

    let end = (
        end_status,
        row.get("end_reason")?,
        row.get::<_, Option<String>>("end_tree")?,
        row.get::<_, Option<bool>>("end_standin")?.unwrap_or(false),
    );

    let (run, start_head, end_head) = (
        row.get("run")?,
        row.get("start_head")?,
        row.get("end_head")?,
    );

    let counts = Counts {
        files: count(row, "end_files")?,
        added: count(row, "end_added")?,
        deleted: count(row, "end_deleted")?,
        end_skipped: count(row, "end_skipped")?,
        start_skipped: count(row, "start_skipped")?,
    };

    let prompt = row.get("prompt")?;

    Ok(side(start.0, start.1, start.2, false).and_then(|start| {
        let end = match end.0 {
            Some(status) => Some((side(status, end.1, end.2, end.3)?, end_head)),
            None => None,
        };

        Ok(Raw {
            run,
            start,
            start_head,
            end,
            counts,
            prompt,
        })
    }))
}

fn side(
    status: String,
    reason: Option<String>,
    tree: Option<String>,
    standin: bool,
) -> Result<Side, OpError> {
    Ok(Side {
        status: parse_enum::<CheckpointStatus>(&status)?,
        reason: optional_enum::<CheckpointReason>(reason)?,
        has_tree: tree.is_some(),
        standin,
    })
}

fn first_line(prompt: Option<String>) -> String {
    let text = prompt.unwrap_or_default();
    let line = text.lines().find(|line| !line.trim().is_empty());

    preview_line(line.unwrap_or_default(), PROMPT_CHARS)
}

pub fn head_moved(start: Option<String>, end: Option<String>) -> Option<HeadMove> {
    match (start, end) {
        (Some(from), Some(to)) if from != to => Some(HeadMove { from, to }),
        _ => None,
    }
}

/* oldest first; reads rows only, runs no git */
pub fn list_turns(
    conn: &Connection,
    chat: ConversationId,
    running: &HashSet<RunId>,
) -> Result<Vec<TurnSummary>, OpError> {
    let mut statement = conn.prepare_cached(TURNS_SQL)?;
    let rows = statement.query_map([chat.to_string()], read_raw)?;
    let mut turns = Vec::new();

    for (index, row) in rows.enumerate() {
        let raw = row??;
        let run_id = RunId(parse_uuid(&raw.run)?);
        let end = raw.end.as_ref();

        let (state, reason) = turn_state(
            raw.start,
            end.map(|(side, _)| *side),
            running.contains(&run_id),
        );

        let counts = &raw.counts;

        turns.push(TurnSummary {
            run_id,
            number: u32::try_from(index + 1).unwrap_or(u32::MAX),
            prompt: first_line(raw.prompt),
            state,
            reason,
            start_saved: raw.start.has_tree,
            files: to_u64(counts.files)?,
            added: to_u64(counts.added)?,
            deleted: to_u64(counts.deleted)?,
            skipped: to_u64(counts.start_skipped)?.max(to_u64(counts.end_skipped)?),
            head_moved: head_moved(raw.start_head, end.and_then(|(_, head)| head.clone())),
        });
    }

    Ok(turns)
}
