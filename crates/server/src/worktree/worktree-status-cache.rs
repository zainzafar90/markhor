use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use futures::StreamExt;
use markhor_contract::ids::WorktreeId;
use markhor_contract::worktree::{Worktree, WorktreeStatus};
use tokio::sync::Semaphore;

use crate::worktree::size::SizeCache;
use crate::worktree::status::{GIT_PARALLEL, status_of, uncommitted_of};
use crate::worktree::status_batch::unpushed_counts;

pub const STATUS_FRESH_FOR: Duration = Duration::from_secs(2);
const MAX_STATUS_ENTRIES: usize = 256;

struct Entry {
    record: Worktree,
    uncommitted: Option<u32>,
    unpushed: Option<u32>,
    at: Option<Instant>,
    refreshing: bool,
}

#[derive(Clone)]
pub struct StatusCache {
    entries: Arc<Mutex<HashMap<WorktreeId, Entry>>>,
    pub(crate) jobs: Arc<Semaphore>,
}

impl Default for StatusCache {
    fn default() -> Self {
        Self {
            entries: Arc::default(),
            jobs: Arc::new(Semaphore::new(GIT_PARALLEL)),
        }
    }
}

impl StatusCache {
    pub fn snapshot(&self, records: Vec<Worktree>, sizes: &SizeCache) -> Vec<WorktreeStatus> {
        let mut entries = self.entries.lock().unwrap_or_else(|e| e.into_inner());
        let mut pending = Vec::new();
        let mut statuses = Vec::with_capacity(records.len());

        for record in records {
            if !entries.contains_key(&record.worktree_id) && entries.len() >= MAX_STATUS_ENTRIES {
                let oldest = entries
                    .iter()
                    .filter(|(_, entry)| !entry.refreshing)
                    .min_by_key(|(_, entry)| entry.at)
                    .map(|(id, _)| *id);

                if let Some(id) = oldest {
                    entries.remove(&id);
                } else {
                    statuses.push(status_of(sizes.clone(), record, None, None));

                    continue;
                }
            }

            let entry = entries.entry(record.worktree_id).or_insert_with(|| Entry {
                record: record.clone(),
                uncommitted: None,
                unpushed: None,
                at: None,
                refreshing: false,
            });
            let fresh = entry.record == record
                && entry.at.is_some_and(|at| at.elapsed() < STATUS_FRESH_FOR);
            let counts = if entry.record == record {
                (entry.uncommitted, entry.unpushed)
            } else {
                (None, None)
            };

            if !fresh && !entry.refreshing {
                if entry.record != record {
                    entry.uncommitted = None;
                    entry.unpushed = None;
                }

                entry.record = record.clone();
                entry.at = None;
                entry.refreshing = true;
                pending.push(record.clone());
            }

            statuses.push(status_of(sizes.clone(), record, counts.0, counts.1));
        }

        drop(entries);

        if !pending.is_empty() {
            self.refresh(pending);
        }

        statuses
    }

    fn refresh(&self, records: Vec<Worktree>) {
        let cache = self.clone();

        tokio::spawn(async move {
            let counts = unpushed_counts(&records, cache.jobs.clone()).await;
            let refreshed: Vec<_> = futures::stream::iter(records)
                .map(|record| {
                    let jobs = cache.jobs.clone();
                    let unpushed = counts.get(&record.worktree_id).copied().flatten();

                    async move {
                        let permit = jobs.acquire_owned().await;
                        let uncommitted = if permit.is_ok() {
                            uncommitted_of(&record).await.ok()
                        } else {
                            None
                        };

                        (record, uncommitted, unpushed)
                    }
                })
                .buffered(GIT_PARALLEL)
                .collect()
                .await;
            let mut entries = cache.entries.lock().unwrap_or_else(|e| e.into_inner());
            let at = Instant::now();

            for (record, uncommitted, unpushed) in refreshed {
                if let Some(entry) = entries.get_mut(&record.worktree_id)
                    && entry.record == record
                {
                    entry.uncommitted = uncommitted;
                    entry.unpushed = unpushed;
                    entry.at = Some(at);
                    entry.refreshing = false;
                }
            }
        });
    }
}

#[cfg(test)]
#[path = "worktree-status-cache-tests.rs"]
mod tests;
