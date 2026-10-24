//! Rebuildable queue projection. The journal is authoritative; `queue_view`
//! plus its watermark is a derived cache that must never claim an event the
//! journal has not committed.

use rusqlite::{Connection, OptionalExtension, TransactionBehavior, params};
use serde::{Deserialize, Serialize};

use super::accept::ACCEPTED_EVENT;
use super::read;
use crate::model::{IntakeError, QueueEntry, QueueView, Receipt};

const NAME: &str = "queue_view";
/// Bump when the fold changes; a mismatched stored version forces a rebuild.
pub const PROJECTION_VERSION: i64 = 1;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "mode", rename_all = "snake_case")]
pub enum CatchUp {
    Current,
    Tail {
        applied: usize,
    },
    Full {
        applied: usize,
        reason: RebuildReason,
    },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RebuildReason {
    Missing,
    IncompatibleVersion,
    GenerationChanged,
    AheadOfJournal,
}

pub fn apply_accepted(
    conn: &Connection,
    conversation_id: &str,
    r: &Receipt,
) -> Result<(), IntakeError> {
    conn.execute(
        "INSERT OR REPLACE INTO queue_view (conversation_id, position, command_id, model, event_seq)
         VALUES (?1, ?2, ?3, ?4, ?5)",
        params![conversation_id, r.queue_position, r.command_id, r.snapshot.model, r.event_seq],
    )?;
    Ok(())
}

pub fn advance_watermark(
    conn: &Connection,
    generation: i64,
    event_seq: i64,
) -> Result<(), IntakeError> {
    conn.execute(
        "INSERT INTO projection_meta (name, schema_version, journal_generation, watermark)
         VALUES (?1, ?2, ?3, ?4)
         ON CONFLICT(name) DO UPDATE SET schema_version = excluded.schema_version,
             journal_generation = excluded.journal_generation, watermark = excluded.watermark",
        params![NAME, PROJECTION_VERSION, generation, event_seq],
    )?;
    Ok(())
}

/// Brings the projection to the committed journal head, replaying only the
/// tail when the stored state is compatible and merely behind.
pub fn catch_up(conn: &mut Connection) -> Result<CatchUp, IntakeError> {
    let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    let generation = read::generation(&tx)?;
    let head: i64 = tx.query_row("SELECT COALESCE(MAX(event_seq), 0) FROM events", [], |r| {
        r.get(0)
    })?;
    let meta: Option<(i64, i64, i64)> = tx
        .query_row(
            "SELECT schema_version, journal_generation, watermark FROM projection_meta WHERE name = ?1",
            [NAME],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?;
    let reason = match meta {
        None => Some(RebuildReason::Missing),
        Some((v, _, _)) if v != PROJECTION_VERSION => Some(RebuildReason::IncompatibleVersion),
        Some((_, g, _)) if g != generation => Some(RebuildReason::GenerationChanged),
        Some((_, _, w)) if w > head => Some(RebuildReason::AheadOfJournal),
        _ => None,
    };
    let after = match (reason, meta) {
        (Some(_), _) => {
            tx.execute("DELETE FROM queue_view", [])?;
            0
        }
        (None, Some((_, _, w))) if w == head => return Ok(CatchUp::Current),
        (None, Some((_, _, w))) => w,
        (None, None) => unreachable!("missing meta always rebuilds"),
    };
    let entries = accepted_after(&tx, None, after)?;
    for (conversation_id, entry) in &entries {
        tx.execute(
            "INSERT OR REPLACE INTO queue_view (conversation_id, position, command_id, model, event_seq)
             VALUES (?1, ?2, ?3, ?4, ?5)",
            params![conversation_id, entry.position, entry.command_id, entry.model, entry.event_seq],
        )?;
    }
    advance_watermark(&tx, generation, head)?;
    tx.commit()?;
    let applied = entries.len();
    Ok(match reason {
        Some(reason) => CatchUp::Full { applied, reason },
        None => CatchUp::Tail { applied },
    })
}

pub fn read_view(conn: &Connection, conversation_id: &str) -> Result<QueueView, IntakeError> {
    let (generation, watermark): (i64, i64) = conn.query_row(
        "SELECT journal_generation, watermark FROM projection_meta WHERE name = ?1",
        [NAME],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )?;
    let mut stmt = conn.prepare(
        "SELECT position, command_id, model, event_seq FROM queue_view
         WHERE conversation_id = ?1 AND event_seq <= ?2 ORDER BY position",
    )?;
    let entries = stmt
        .query_map(params![conversation_id, watermark], |r| {
            Ok(QueueEntry {
                position: r.get(0)?,
                command_id: r.get(1)?,
                model: r.get(2)?,
                event_seq: r.get(3)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(QueueView {
        environment_id: read::environment_id(conn)?,
        conversation_id: conversation_id.into(),
        journal_generation: generation,
        watermark,
        entries,
    })
}

/// Pure fold of the journal for one conversation; independent of the view.
pub fn fold(conn: &Connection, conversation_id: &str) -> Result<Vec<QueueEntry>, IntakeError> {
    let mut entries: Vec<_> = accepted_after(conn, Some(conversation_id), 0)?
        .into_iter()
        .map(|(_, e)| e)
        .collect();
    entries.sort_by_key(|e| e.position);
    Ok(entries)
}

fn accepted_after(
    conn: &Connection,
    conversation_id: Option<&str>,
    after: i64,
) -> Result<Vec<(String, QueueEntry)>, IntakeError> {
    let mut stmt = conn.prepare(
        "SELECT event_seq, conversation_id, payload FROM events
         WHERE event_type = ?1 AND event_seq > ?2 AND (?3 IS NULL OR conversation_id = ?3)
         ORDER BY event_seq",
    )?;
    let rows = stmt.query_map(params![ACCEPTED_EVENT, after, conversation_id], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
        ))
    })?;
    let mut out = Vec::new();
    for row in rows {
        let (event_seq, conv, payload) = row?;
        let p: serde_json::Value = serde_json::from_str(&payload)
            .map_err(|e| IntakeError::Persistence(format!("event {event_seq}: {e}")))?;
        let malformed =
            || IntakeError::Persistence(format!("event {event_seq}: malformed accepted payload"));
        let entry = QueueEntry {
            position: p["queue_position"].as_i64().ok_or_else(malformed)?,
            command_id: p["command_id"].as_str().ok_or_else(malformed)?.into(),
            model: p["snapshot"]["model"]
                .as_str()
                .ok_or_else(malformed)?
                .into(),
            event_seq,
        };
        out.push((conv, entry));
    }
    Ok(out)
}
