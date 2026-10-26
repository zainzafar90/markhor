use std::collections::HashSet;

use rusqlite::{Connection, Row};
use serde::de::DeserializeOwned;
use zenro_contract::checkpoint::{CheckpointReason, CheckpointStatus};
use zenro_contract::ids::{ConversationId, RunId};
use zenro_contract::turn_diff::{HeadMove, TurnSummary};

use crate::checkpoint::turn_state::{Side, turn_state};
use crate::command::receipt::parse_uuid;
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::timeline::preview::preview_line;

const PROMPT_CHARS: usize = 120;

/* one pass over stored rows; the prompt comes from the turn's user block */
const TURNS_SQL: &str = "SELECT s.run_id, s.status, s.reason, s.tree_id, s.head,
        e.status, e.reason, e.tree_id, e.head, e.skipped, e.files, e.added, e.deleted, e.standin,
        s.skipped, substr(b.text, 1, 1000)
    FROM checkpoints s
    LEFT JOIN checkpoints e ON e.run_id = s.run_id AND e.kind = 'end'
    LEFT JOIN run_dispatches d ON d.run_id = s.run_id
    LEFT JOIN blocks b ON b.block_id = 'cmd:' || d.command_id
    WHERE s.conversation_id = ?1 AND s.kind = 'start' AND b.rewind_id IS NULL
    ORDER BY s.checkpoint_id";

pub fn parse_enum<T: DeserializeOwned>(text: &str) -> Result<T, OpError> {
    serde_json::from_value(serde_json::Value::String(text.to_owned()))
        .map_err(|_| OpError::Persistence(format!("checkpoint row holds unknown value {text:?}")))
}

fn optional_enum<T: DeserializeOwned>(text: Option<String>) -> Result<Option<T>, OpError> {
    text.map(|text| parse_enum(&text)).transpose()
}

struct Raw {
    run: String,
    start: Side,
    start_head: Option<String>,
    end: Option<(Side, Option<String>)>,
    /* end files, added, deleted, skipped; then the start's skipped */
    counts: [i64; 5],
    prompt: Option<String>,
}

/* columns an absent end leaves NULL read as zero */
fn count(row: &Row<'_>, at: usize) -> rusqlite::Result<i64> {
    Ok(row.get::<_, Option<i64>>(at)?.unwrap_or(0))
}

fn read_raw(row: &Row<'_>) -> Result<Result<Raw, OpError>, rusqlite::Error> {
    let start = (row.get(1)?, row.get(2)?, row.get::<_, Option<String>>(3)?);
    let end_status: Option<String> = row.get(5)?;
    let end = (
        end_status,
        row.get(6)?,
        row.get::<_, Option<String>>(7)?,
        row.get::<_, Option<bool>>(13)?.unwrap_or(false),
    );
    let (run, start_head, end_head) = (row.get(0)?, row.get(4)?, row.get(8)?);
    let counts = [
        count(row, 10)?,
        count(row, 11)?,
        count(row, 12)?,
        count(row, 9)?,
        count(row, 14)?,
    ];
    let prompt = row.get(15)?;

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

/* every turn that saved a start, oldest first; no git runs */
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
        let [files, added, deleted, end_skipped, start_skipped] = raw.counts.map(to_u64);

        turns.push(TurnSummary {
            run_id,
            number: u32::try_from(index + 1).unwrap_or(u32::MAX),
            prompt: first_line(raw.prompt),
            state,
            reason,
            files: files?,
            added: added?,
            deleted: deleted?,
            skipped: start_skipped?.max(end_skipped?),
            head_moved: head_moved(raw.start_head, end.and_then(|(_, head)| head.clone())),
        });
    }

    Ok(turns)
}
