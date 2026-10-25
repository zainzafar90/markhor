use std::collections::HashSet;

use rusqlite::{Connection, params};
use zenro_contract::chat_find::{ChatFindResults, ordinal_steps};
use zenro_contract::ids::ConversationId;

use crate::find::count::count_matches;
use crate::find::query::{FindQuery, phrase_expression};
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::search::read::ensure_conversation;
use crate::store::handle::Store;

/* bounds pathological queries; a 50k chat fits */
pub const MAX_LISTED_BLOCKS: usize = 50_000;

const CANDIDATES_SQL: &str = "SELECT rowid FROM block_search WHERE block_search MATCH ?1";

/* the primary key index covers this, newest first */
const CHAT_ROWS_SQL: &str =
    "SELECT ordinal, rowid FROM blocks WHERE conversation_id = ?1 ORDER BY ordinal DESC";

const BODY_SQL: &str = "SELECT CASE kind WHEN 'tool'
        THEN COALESCE(input_preview, '') || char(10) || COALESCE(output_preview, '')
        ELSE COALESCE(text, '') END
    FROM blocks WHERE rowid = ?1";

const NEWEST_SQL: &str = "SELECT COALESCE(MAX(ordinal), 0) FROM blocks WHERE conversation_id = ?1";

struct Listed {
    ordinals: Vec<u64>,
    counts: Vec<u32>,
    truncated: bool,
}

pub async fn find_in_chat(
    store: &Store,
    conversation_id: ConversationId,
    query: FindQuery,
) -> Result<ChatFindResults, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            let tx = conn.transaction()?;

            ensure_conversation(&tx, conversation_id)?;

            let chat = conversation_id.to_string();
            let newest: i64 = tx.query_row(NEWEST_SQL, params![chat], |row| row.get(0))?;
            let listed = list_matches(&tx, &chat, &query)?;

            Ok(ChatFindResults {
                environment_id: meta.environment_id,
                query: query.text,
                steps: ordinal_steps(&listed.ordinals),
                counts: listed.counts,
                newest_ordinal: to_u64(newest)?,
                truncated: listed.truncated,
            })
        })
        .await
}

fn candidates(conn: &Connection, query: &FindQuery) -> Result<HashSet<i64>, OpError> {
    let mut statement = conn.prepare_cached(CANDIDATES_SQL)?;
    let rows = statement.query_map(params![phrase_expression(&query.words)], |row| row.get(0))?;

    Ok(rows.collect::<Result<_, _>>()?)
}

/* the index narrows; count_matches decides */
fn list_matches(conn: &Connection, chat: &str, query: &FindQuery) -> Result<Listed, OpError> {
    let mut listed = Listed {
        ordinals: Vec::new(),
        counts: Vec::new(),
        truncated: false,
    };

    if query.words.is_empty() {
        return Ok(listed);
    }

    let candidates = candidates(conn, query)?;
    let mut rows = conn.prepare_cached(CHAT_ROWS_SQL)?;
    let mut body = conn.prepare_cached(BODY_SQL)?;
    let chat_rows = rows.query_map(params![chat], |row| {
        Ok((row.get::<_, i64>(0)?, row.get::<_, i64>(1)?))
    })?;

    for row in chat_rows {
        let (ordinal, rowid) = row?;

        if !candidates.contains(&rowid) {
            continue;
        }

        let text: String = body.query_row(params![rowid], |row| row.get(0))?;
        let count = count_matches(&text, &query.words);

        if count == 0 {
            continue;
        }

        if listed.ordinals.len() == MAX_LISTED_BLOCKS {
            listed.truncated = true;
            break;
        }

        listed.ordinals.push(to_u64(ordinal)?);
        listed.counts.push(count);
    }

    listed.ordinals.reverse();
    listed.counts.reverse();

    Ok(listed)
}
