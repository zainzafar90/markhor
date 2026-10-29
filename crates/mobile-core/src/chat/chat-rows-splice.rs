use std::collections::HashSet;

use crate::chat::chat_rows::RowStore;
use crate::chat::chat_rows_log::Change;
use crate::ffi::ffi_records_chat::{ChatRow, RowBody};

impl RowStore {
    pub fn position(&self, key: &str) -> Option<usize> {
        self.index.get(key).copied()
    }

    #[cfg(test)]
    pub fn len(&self) -> usize {
        self.rows.len()
    }

    fn insert_at(&mut self, at: usize, key: &str, body: RowBody) {
        let revision = self.note(key, Change::Insert);

        self.rows.insert(
            at,
            ChatRow {
                key: key.to_owned(),
                revision,
                body,
            },
        );
        self.reindex_from(at);
    }

    pub(crate) fn reindex_from(&mut self, from: usize) {
        for (at, row) in self.rows.iter().enumerate().skip(from) {
            self.index.insert(row.key.clone(), at);
        }
    }

    fn remove_keys(&mut self, doomed: &HashSet<String>) {
        let first = self.rows.iter().position(|row| doomed.contains(&row.key));

        for key in doomed {
            if self.index.contains_key(key) {
                self.note(key, Change::Remove);
                self.index.remove(key);
            }
        }

        self.rows.retain(|row| !doomed.contains(&row.key));

        if let Some(first) = first {
            self.reindex_from(first);
        }
    }

    /* the rows from pos on become exactly these, changing only what differs */
    pub fn replace_from(&mut self, pos: usize, wanted: Vec<(String, RowBody)>) {
        let keep: HashSet<&str> = wanted.iter().map(|(key, _)| key.as_str()).collect();
        let doomed: HashSet<String> = self
            .rows
            .iter()
            .skip(pos)
            .filter(|row| !keep.contains(row.key.as_str()))
            .map(|row| row.key.clone())
            .collect();

        self.remove_keys(&doomed);

        for (offset, (key, body)) in wanted.into_iter().enumerate() {
            let at = pos + offset;

            match self.rows.get(at) {
                Some(row) if row.key == key => {
                    self.update(&key, body);
                }
                _ => {
                    let moved = self.index.contains_key(&key);

                    if moved {
                        self.remove_keys(&HashSet::from([key.clone()]));
                    }

                    self.insert_at(at.min(self.rows.len()), &key, body);
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "chat-rows-splice-tests.rs"]
mod tests;
