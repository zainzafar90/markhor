use std::collections::HashMap;

use rusqlite::{Connection, params};

use crate::find::count::count_matches;
use crate::find::hidden::hides_match;
use crate::find::query::phrase_expression;
use crate::find::visible::visible_text;
use crate::op_error::OpError;

const CANDIDATES_SQL: &str = "SELECT rowid FROM block_search WHERE block_search MATCH ?1";

const BODY_SQL: &str = "SELECT kind, CASE kind WHEN 'tool'
        THEN COALESCE(input_preview, '') || char(10) || COALESCE(output_preview, '')
        ELSE COALESCE(text, '') END
    FROM blocks WHERE rowid = ?1";

/* only replies render markdown */
const REPLY_KIND: &str = "assistant_text";

fn shown_count(kind: &str, text: &str, words: &[String]) -> u32 {
    if kind == REPLY_KIND {
        count_matches(&visible_text(text), words)
    } else {
        count_matches(text, words)
    }
}

/* non-ASCII words: the index narrows, the text decides */
pub fn text_counts(
    conn: &Connection,
    words: &[String],
    in_chat: &dyn Fn(i64) -> bool,
) -> Result<HashMap<i64, u32>, OpError> {
    let mut candidates = conn.prepare_cached(CANDIDATES_SQL)?;
    let mut body = conn.prepare_cached(BODY_SQL)?;
    let mut rows = candidates.query(params![phrase_expression(words)])?;
    let mut counts = HashMap::new();

    while let Some(row) = rows.next()? {
        let rowid: i64 = row.get(0)?;

        if !in_chat(rowid) {
            continue;
        }

        let (kind, text): (String, String) =
            body.query_row(params![rowid], |row| Ok((row.get(0)?, row.get(1)?)))?;
        let count = shown_count(&kind, &text, words);

        if count > 0 {
            counts.insert(rowid, count);
        }
    }

    Ok(counts)
}

/* NULL or missing marks: not yet stored */
const MARKS_SQL: &str = "SELECT b.rowid, h.marks FROM blocks b
    LEFT JOIN block_hidden h ON h.rowid = b.rowid
    WHERE b.kind = 'assistant_text'
        AND b.rowid IN (SELECT rowid FROM block_search WHERE block_search MATCH ?1)";

const REPLY_SQL: &str = "SELECT text FROM blocks WHERE rowid = ?1";

fn text_error(error: rusqlite::types::FromSqlError) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(1, rusqlite::types::Type::Text, Box::new(error))
}

/* index counts link targets; recount as shown */
pub fn shown_recount(
    conn: &Connection,
    words: &[String],
    in_chat: &dyn Fn(i64) -> bool,
    counts: &mut HashMap<i64, u32>,
) -> Result<(), OpError> {
    let mut statement = conn.prepare_cached(MARKS_SQL)?;
    let mut reply = conn.prepare_cached(REPLY_SQL)?;
    let mut rows = statement.query(params![phrase_expression(words)])?;

    while let Some(row) = rows.next()? {
        let rowid: i64 = row.get(0)?;

        if !in_chat(rowid) {
            continue;
        }

        let marks = row.get_ref(1)?.as_str_or_null().map_err(text_error)?;

        if marks.is_some_and(|marks| !hides_match(marks, words)) {
            continue;
        }

        let text: String = reply.query_row(params![rowid], |row| row.get(0))?;

        match count_matches(&visible_text(&text), words) {
            0 => counts.remove(&rowid),
            count => counts.insert(rowid, count),
        };
    }

    Ok(())
}
