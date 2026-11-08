use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use markhor_contract::project_search::SearchIndexState;

use crate::git::capped::Flow;
use crate::op_error::OpError;
use crate::project::paths::path_not_found;
use crate::project_search::index_delta::added;
use crate::project_search::index_entry::Index;
use crate::project_search::index_load::Safe;
use crate::project_search::index_match::Matcher;
use crate::project_search::index_scan::{Done, Scan, scan};
use crate::project_search::index_store::{IndexStore, Lookup};
use crate::project_search::parse::{Collector, Record};
use crate::project_search::request::SearchRequest;
use crate::project_search::run::{MAX_BYTES, Searched, TIMEOUT};

/* first search waits this long for small build */
pub const INDEX_WAIT: Duration = Duration::from_millis(300);

/* indexes this small refresh before every search */
const SYNC_FILES: usize = 5_000;

/* larger ones refresh behind search once this old */
const REFRESH_AFTER: Duration = Duration::from_secs(5);

pub enum Answer {
    Done(Searched),
    /* still building: the caller scans with git instead */
    Indexing,
    Unavailable,
}

struct CancelOnDrop(Arc<AtomicBool>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/* starts build or refresh; answers at once */
pub fn warm(store: &IndexStore, root: &Path) -> SearchIndexState {
    match store.lookup(root) {
        Lookup::Ready(index) => {
            refresh_if_stale(store, root, &index);

            SearchIndexState::Ready
        }
        Lookup::Building(_) => SearchIndexState::Indexing,
        Lookup::Unavailable => SearchIndexState::Unavailable,
    }
}

fn refresh_if_stale(store: &IndexStore, root: &Path, index: &Arc<Index>) {
    if index.built.elapsed() > REFRESH_AFTER {
        store.refresh_later(root, index.clone());
    }
}

/* early answer when no index ready within `wait` */
async fn ready_index(
    store: &IndexStore,
    root: &Path,
    wait: Duration,
) -> Result<Arc<Index>, Answer> {
    match store.lookup(root) {
        Lookup::Ready(index) => Ok(index),
        Lookup::Unavailable => Err(Answer::Unavailable),
        Lookup::Building(mut done) => {
            if tokio::time::timeout(wait, done.wait_for(|built| *built))
                .await
                .is_err()
            {
                return Err(Answer::Indexing);
            }

            match store.lookup(root) {
                Lookup::Ready(index) => Ok(index),
                Lookup::Building(_) => Err(Answer::Indexing),
                Lookup::Unavailable => Err(Answer::Unavailable),
            }
        }
    }
}

pub async fn indexed(
    store: &IndexStore,
    root: &Path,
    request: &SearchRequest,
    wait: Duration,
) -> Result<Answer, OpError> {
    let matcher = Matcher::new(request)?;
    let index = match ready_index(store, root, wait).await {
        Ok(index) => index,
        Err(answer) => return Ok(answer),
    };
    let (index, added) = if index.entries.len() <= SYNC_FILES {
        (store.refresh(root, index).await, Vec::new())
    } else {
        refresh_if_stale(store, root, &index);

        let added = added(root, &index).await;

        (index, added)
    };
    let added = Index::new(added, Duration::ZERO);
    let cancel = Arc::new(AtomicBool::new(false));
    let _guard = CancelOnDrop(cancel.clone());
    let root = root.to_path_buf();
    let within = request
        .within
        .as_ref()
        .map(|path| path.to_string_lossy().into_owned());
    let work = tokio::task::spawn_blocking(move || {
        let mut safe = Safe::open(&root).map_err(|_| path_not_found())?;
        let mut collector = Collector::default();
        let mut raw = 0;
        let mut cut = false;
        let ctx = Scan {
            root: &root,
            matcher: &matcher,
            within: within.as_deref(),
            cancel: &cancel,
            deadline: Instant::now() + TIMEOUT,
        };
        let mut sink = |record: Record| {
            raw += git_line_bytes(&record);

            if raw > MAX_BYTES {
                cut = true;

                return Flow::Stop;
            }

            collector.accept(record)
        };
        let mut done = scan(&index, &ctx, &mut safe, &mut sink);

        if done == Done::Finished {
            done = scan(&added, &ctx, &mut safe, &mut sink);
        }

        let (files, capped) = collector.finish();

        Ok::<_, OpError>(Searched {
            files,
            capped,
            partial: cut || done == Done::TimedOut,
            indexing: false,
        })
    });
    let searched = work
        .await
        .map_err(|error| OpError::Persistence(format!("project search task failed: {error}")))??;

    Ok(Answer::Done(searched))
}

/* bytes `git grep -z` prints for this match */
fn git_line_bytes(record: &Record) -> usize {
    let digits = |number: usize| number.to_string().len();

    record.path.len()
        + 1
        + digits(record.line as usize)
        + 1
        + digits(record.column)
        + 1
        + record.text.len()
        + 1
}

#[cfg(test)]
#[path = "project-search-index-run-tests.rs"]
mod tests;
