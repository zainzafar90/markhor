use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_contract::project_search::SearchIndexState;

use crate::op_error::OpError;
use crate::project_search::index_delta::{LIST_WAIT, added};
use crate::project_search::index_entry::Index;
use crate::project_search::index_match::Matcher;
use crate::project_search::index_store::{IndexStore, Lookup};
use crate::project_search::request::SearchRequest;
use crate::project_search::run::{Searched, TIMEOUT};
use crate::project_search::scan_run::scan_indexes;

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
    indexed_with(store, root, request, wait, LIST_WAIT).await
}

/* `list_wait` caps the big-folder listing; tests lengthen it */
pub async fn indexed_with(
    store: &IndexStore,
    root: &Path,
    request: &SearchRequest,
    wait: Duration,
    list_wait: Duration,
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

        let added = added(root, &index, list_wait).await;

        (index, added)
    };
    let within = request
        .within
        .as_ref()
        .map(|path| path.to_string_lossy().into_owned());
    let searched = scan_indexes(
        root,
        within,
        matcher,
        index,
        Index::new(added, Duration::ZERO),
        Instant::now() + TIMEOUT,
    )
    .await?;

    Ok(Answer::Done(searched))
}

#[cfg(test)]
#[path = "project-search-index-run-tests.rs"]
mod tests;
