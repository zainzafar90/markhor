use std::collections::HashMap;

use rusqlite::{Connection, params};

use crate::find::count::count_matches;
use crate::find::query::phrase_expression;
use crate::op_error::OpError;

const CANDIDATES_SQL: &str = "SELECT rowid FROM block_search WHERE block_search MATCH ?1";

const BODY_SQL: &str = "SELECT CASE kind WHEN 'tool'
        THEN COALESCE(input_preview, '') || char(10) || COALESCE(output_preview, '')
        ELSE COALESCE(text, '') END
    FROM blocks WHERE rowid = ?1";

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

        let text: String = body.query_row(params![rowid], |row| row.get(0))?;
        let count = count_matches(&text, words);

        if count > 0 {
            counts.insert(rowid, count);
        }
    }

    Ok(counts)
}
