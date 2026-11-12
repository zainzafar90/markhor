use std::collections::HashSet;
use std::path::Path;

use markhor_contract::chat_find::{ChatFindResults, ordinal_steps};
use markhor_contract::ids::ConversationId;
use rusqlite::{Connection, params};

use crate::find::prefetch::prefetch_once;
use crate::find::query::FindQuery;
use crate::find::text::{shown_recount, text_counts};
use crate::find::vocab::{index_counts, index_counts_words};
use crate::journal::append::to_u64;
use crate::op_error::OpError;
use crate::search::read::ensure_conversation;
use crate::store::handle::Store;

/* bounds pathological queries; a 50k chat fits */
pub const MAX_LISTED_BLOCKS: usize = 50_000;

/* the primary key index covers this */
const CHAT_ROWS_SQL: &str = "SELECT rowid, ordinal FROM blocks WHERE conversation_id = ?1";

/* tiny partial index; no other row reads */
const REWOUND_ROWS_SQL: &str = "SELECT rowid FROM blocks INDEXED BY blocks_rewound
    WHERE conversation_id = ?1 AND rewind_id IS NOT NULL";

/* hidden blocks still count: client holds them too */
const NEWEST_SQL: &str = "SELECT COALESCE(MAX(ordinal), 0) FROM blocks WHERE conversation_id = ?1";

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Listed {
    pub ordinals: Vec<u64>,
    pub counts: Vec<u32>,
    pub truncated: bool,
}

pub async fn find_in_chat(
    store: &Store,
    conversation_id: ConversationId,
    query: FindQuery,
) -> Result<ChatFindResults, OpError> {
    let meta = store.meta();

    store
        .read(move |conn| {
            prefetch_once(conn.path().map(Path::new));

            let tx = conn.transaction()?;

            ensure_conversation(&tx, conversation_id)?;

            let chat = chat_rows(&tx, &conversation_id.to_string())?;
            let newest = to_u64(tx.query_row(
                NEWEST_SQL,
                params![conversation_id.to_string()],
                |row| row.get(0),
            )?)?;
            let listed = list_matches(&tx, &chat, &query.words)?;

            Ok(ChatFindResults {
                environment_id: meta.environment_id,
                query: query.text,
                steps: ordinal_steps(&listed.ordinals),
                counts: listed.counts,
                newest_ordinal: newest,
                truncated: listed.truncated,
            })
        })
        .await
}

/* sorted by rowid: probes binary search */
type ChatRows = Vec<(i64, u64)>;

fn chat_rows(conn: &Connection, chat: &str) -> Result<ChatRows, OpError> {
    let mut statement = conn.prepare_cached(CHAT_ROWS_SQL)?;
    let mut rows = statement.query(params![chat])?;
    let mut chat_rows = ChatRows::new();

    while let Some(row) = rows.next()? {
        chat_rows.push((row.get(0)?, to_u64(row.get(1)?)?));
    }

    chat_rows.sort_unstable();

    let mut statement = conn.prepare_cached(REWOUND_ROWS_SQL)?;
    let rewound = statement
        .query_map(params![chat], |row| row.get::<_, i64>(0))?
        .collect::<Result<HashSet<_>, _>>()?;

    chat_rows.retain(|(rowid, _)| !rewound.contains(rowid));

    Ok(chat_rows)
}

fn ordinal_of(chat: &ChatRows, rowid: i64) -> Option<u64> {
    chat.binary_search_by_key(&rowid, |&(id, _)| id)
        .ok()
        .map(|at| chat[at].1)
}

fn list_matches(conn: &Connection, chat: &ChatRows, words: &[String]) -> Result<Listed, OpError> {
    if words.is_empty() {
        return Ok(Listed::default());
    }

    let in_chat = |rowid: i64| ordinal_of(chat, rowid).is_some();
    let counts = if index_counts_words(words) {
        let mut counts = index_counts(conn, words, &in_chat)?;
        shown_recount(conn, words, &in_chat, &mut counts)?;
        counts
    } else {
        text_counts(conn, words, &in_chat)?
    };
    let mut found: Vec<(u64, u32)> = counts
        .into_iter()
        .filter_map(|(rowid, count)| ordinal_of(chat, rowid).map(|ordinal| (ordinal, count)))
        .collect();

    found.sort_unstable();

    Ok(newest(found))
}

/* oldest first; past cap, newest blocks stay */
pub fn newest(found: Vec<(u64, u32)>) -> Listed {
    let truncated = found.len() > MAX_LISTED_BLOCKS;
    let kept = &found[found.len().saturating_sub(MAX_LISTED_BLOCKS)..];

    Listed {
        ordinals: kept.iter().map(|&(ordinal, _)| ordinal).collect(),
        counts: kept.iter().map(|&(_, count)| count).collect(),
        truncated,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn over_the_cap_the_newest_blocks_are_kept_in_order() {
        let found: Vec<(u64, u32)> = (1..=MAX_LISTED_BLOCKS as u64 + 2).map(|o| (o, 1)).collect();
        let listed = newest(found);

        assert!(listed.truncated);
        assert_eq!(listed.ordinals.len(), MAX_LISTED_BLOCKS);
        assert_eq!(listed.ordinals[0], 3);
    }

    #[test]
    fn under_the_cap_everything_is_listed() {
        assert_eq!(
            newest(vec![(2, 1), (5, 3)]),
            Listed {
                ordinals: vec![2, 5],
                counts: vec![1, 3],
                truncated: false
            }
        );
    }
}
