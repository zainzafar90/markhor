use std::collections::HashMap;

use rusqlite::{Connection, params};

use crate::op_error::OpError;

/* per connection; reads the FTS index, not the text */
const VOCAB_DDL: &str = "CREATE VIRTUAL TABLE IF NOT EXISTS temp.block_find_vocab
    USING fts5vocab(main, block_search, instance)";

const WORD_SQL: &str = "SELECT doc, offset FROM temp.block_find_vocab WHERE term = ?1";

const PREFIX_SQL: &str =
    "SELECT doc, offset FROM temp.block_find_vocab WHERE term >= ?1 AND term < ?2";

type Offsets = HashMap<i64, Vec<i64>>;

/* ASCII folds the same in Rust and unicode61 */
pub fn index_counts_words(words: &[String]) -> bool {
    !words.is_empty() && words.iter().all(|word| word.is_ascii())
}

/* token offsets per chat block; the last word is a prefix */
fn offsets(
    conn: &Connection,
    word: &str,
    last: bool,
    in_chat: &dyn Fn(i64) -> bool,
) -> Result<Offsets, OpError> {
    let mut found = Offsets::new();
    let mut keep = |doc: i64, offset: i64| {
        if in_chat(doc) {
            found.entry(doc).or_default().push(offset);
        }
    };

    if last {
        let mut statement = conn.prepare_cached(PREFIX_SQL)?;
        let mut rows = statement.query(params![word, format!("{word}\u{10FFFF}")])?;

        while let Some(row) = rows.next()? {
            keep(row.get(0)?, row.get(1)?);
        }
    } else {
        let mut statement = conn.prepare_cached(WORD_SQL)?;
        let mut rows = statement.query(params![word])?;

        while let Some(row) = rows.next()? {
            keep(row.get(0)?, row.get(1)?);
        }
    }

    for list in found.values_mut() {
        list.sort_unstable();
    }

    Ok(found)
}

/* non-overlapping runs of consecutive tokens */
pub fn phrase_count(starts: &[i64], rest: &[&[i64]]) -> u32 {
    let mut count = 0;
    let mut free_from = i64::MIN;

    for &start in starts {
        let whole = rest
            .iter()
            .enumerate()
            .all(|(index, offsets)| offsets.binary_search(&(start + 1 + index as i64)).is_ok());

        if start >= free_from && whole {
            count += 1;
            free_from = start + 1 + rest.len() as i64;
        }
    }

    count
}

/* one word needs counts, not positions */
fn prefix_counts(
    conn: &Connection,
    word: &str,
    in_chat: &dyn Fn(i64) -> bool,
) -> Result<HashMap<i64, u32>, OpError> {
    let mut statement = conn.prepare_cached(PREFIX_SQL)?;
    let mut rows = statement.query(params![word, format!("{word}\u{10FFFF}")])?;
    let mut counts = HashMap::new();

    while let Some(row) = rows.next()? {
        let doc: i64 = row.get(0)?;

        if in_chat(doc) {
            *counts.entry(doc).or_insert(0) += 1;
        }
    }

    Ok(counts)
}

/* matches per block rowid, from token positions */
pub fn index_counts(
    conn: &Connection,
    words: &[String],
    in_chat: &dyn Fn(i64) -> bool,
) -> Result<HashMap<i64, u32>, OpError> {
    conn.execute_batch(VOCAB_DDL)?;

    if let [word] = words {
        return prefix_counts(conn, word, in_chat);
    }

    let lists = words
        .iter()
        .enumerate()
        .map(|(index, word)| offsets(conn, word, index + 1 == words.len(), in_chat))
        .collect::<Result<Vec<_>, _>>()?;
    let Some((first, rest)) = lists.split_first() else {
        return Ok(HashMap::new());
    };
    let mut counts = HashMap::new();

    for (doc, starts) in first {
        let others: Option<Vec<&[i64]>> = rest
            .iter()
            .map(|list| list.get(doc).map(Vec::as_slice))
            .collect();
        let count = others.map_or(0, |others| phrase_count(starts, &others));

        if count > 0 {
            counts.insert(*doc, count);
        }
    }

    Ok(counts)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_phrase_needs_each_next_word_one_token_on() {
        assert_eq!(phrase_count(&[0, 5, 9], &[&[1, 10], &[2, 11]]), 2);
        assert_eq!(phrase_count(&[0, 5], &[&[7]]), 0);
    }

    #[test]
    fn repeated_words_never_overlap() {
        assert_eq!(phrase_count(&[0, 1, 2, 3], &[&[0, 1, 2, 3]]), 2);
    }

    #[test]
    fn one_word_counts_every_instance() {
        assert_eq!(phrase_count(&[4, 8, 9], &[]), 3);
    }

    #[test]
    fn only_ascii_words_use_the_index() {
        assert!(index_counts_words(&["queue".into(), "2".into()]));
        assert!(!index_counts_words(&["café".into()]));
        assert!(!index_counts_words(&[]));
    }
}
