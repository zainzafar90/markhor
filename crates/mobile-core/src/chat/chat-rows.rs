use std::collections::{HashMap, VecDeque};

use crate::chat::chat_rows_log::{Change, Entry, fold};
use crate::ffi::ffi_records_chat::{ChatRow, RowBody, RowDelta, RowInsert};
use crate::rich::rich_model::RichBlock;

const LOG_CAP: usize = 512;

#[derive(Default)]
pub struct RowStore {
    pub(crate) rows: Vec<ChatRow>,
    pub(crate) index: HashMap<String, usize>,
    log: VecDeque<Entry>,
    revision: u64,
    floor: u64,
}

impl RowStore {
    #[cfg(test)]
    pub fn revision(&self) -> u64 {
        self.revision
    }

    pub fn keys(&self) -> Vec<String> {
        self.rows.iter().map(|row| row.key.clone()).collect()
    }

    pub fn get(&self, key: &str) -> Option<&ChatRow> {
        self.index.get(key).and_then(|at| self.rows.get(*at))
    }

    pub(crate) fn note(&mut self, key: &str, change: Change) -> u64 {
        self.revision += 1;
        self.log.push_back(Entry {
            revision: self.revision,
            key: key.to_owned(),
            change,
        });

        while self.log.len() > LOG_CAP {
            if let Some(dropped) = self.log.pop_front() {
                self.floor = dropped.revision;
            }
        }

        self.revision
    }

    pub(crate) fn reindex(&mut self) {
        self.index = self
            .rows
            .iter()
            .enumerate()
            .map(|(at, row)| (row.key.clone(), at))
            .collect();
    }

    pub fn push(&mut self, key: &str, body: RowBody) {
        if self.index.contains_key(key) {
            self.update(key, body);

            return;
        }

        let revision = self.note(key, Change::Insert);

        self.index.insert(key.to_owned(), self.rows.len());
        self.rows.push(ChatRow {
            key: key.to_owned(),
            revision,
            body,
        });
    }

    pub fn update(&mut self, key: &str, body: RowBody) -> bool {
        let Some(at) = self.index.get(key).copied() else {
            return false;
        };

        if self.rows.get(at).is_some_and(|row| row.body == body) {
            return true;
        }

        let revision = self.note(key, Change::Update);

        if let Some(row) = self.rows.get_mut(at) {
            row.revision = revision;
            row.body = body;
        }

        true
    }

    /* moves an assistant row's blocks out; the caller puts them back */
    pub fn take_blocks(&mut self, key: &str) -> Vec<RichBlock> {
        let at = self.index.get(key).copied();

        match at
            .and_then(|at| self.rows.get_mut(at))
            .map(|row| &mut row.body)
        {
            Some(RowBody::Assistant { blocks, .. }) => std::mem::take(blocks),
            _ => Vec::new(),
        }
    }

    pub fn remove(&mut self, key: &str) -> bool {
        let Some(at) = self.index.get(key).copied() else {
            return false;
        };

        self.note(key, Change::Remove);
        self.rows.remove(at);
        self.reindex();

        true
    }

    /* older pages arrive oldest first, landing before rows */
    pub fn prepend(&mut self, older: Vec<(String, RowBody)>) {
        let mut head = Vec::with_capacity(older.len());

        let mut seen = std::collections::HashSet::new();

        for (key, body) in older {
            if self.index.contains_key(&key) || !seen.insert(key.clone()) {
                continue;
            }

            let revision = self.note(&key, Change::Insert);

            head.push(ChatRow {
                key,
                revision,
                body,
            });
        }

        head.append(&mut self.rows);
        self.rows = head;
        self.reindex();
    }

    pub fn delta_since(&self, since: u64) -> RowDelta {
        let mut delta = RowDelta {
            revision: self.revision,
            reset: since == 0 || since < self.floor || since > self.revision,
            keys: Vec::new(),
            total: u32::try_from(self.rows.len()).unwrap_or(u32::MAX),
            inserted: Vec::new(),
            updated: Vec::new(),
            removed: Vec::new(),
        };

        if delta.reset {
            delta.keys = self.keys();

            return delta;
        }

        if since == self.revision {
            return delta;
        }

        let start = self.log.partition_point(|entry| entry.revision <= since);
        let (mut inserted, mut updated, mut removed) = (Vec::new(), Vec::new(), Vec::new());

        for entry in self.log.iter().skip(start) {
            fold(&mut inserted, &mut updated, &mut removed, entry);
        }

        delta.inserted = self.place(inserted);
        delta.updated = updated;
        delta.removed = removed;

        delta
    }

    fn place(&self, keys: Vec<String>) -> Vec<RowInsert> {
        let mut placed: Vec<RowInsert> = keys
            .into_iter()
            .filter_map(|key| {
                let index = u32::try_from(*self.index.get(&key)?).ok()?;

                Some(RowInsert { key, index })
            })
            .collect();

        placed.sort_by_key(|insert| insert.index);

        placed
    }
}

#[cfg(test)]
#[path = "chat-rows-tests.rs"]
mod tests;
