use std::path::Path;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use crate::git::capped::Flow;
use crate::op_error::OpError;
use crate::project::paths::path_not_found;
use crate::project_search::index_entry::Index;
use crate::project_search::index_load::Safe;
use crate::project_search::index_match::Matcher;
use crate::project_search::index_scan::{Done, Scan, scan};
use crate::project_search::parse::{Collector, Record};
use crate::project_search::run::{MAX_BYTES, Searched};

struct CancelOnDrop(Arc<AtomicBool>);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.store(true, Ordering::Relaxed);
    }
}

/* both indexes scanned in order; dropping stops the scan */
pub async fn scan_indexes(
    root: &Path,
    within: Option<String>,
    matcher: Matcher,
    first: Arc<Index>,
    second: Index,
    deadline: Instant,
) -> Result<Searched, OpError> {
    let cancel = Arc::new(AtomicBool::new(false));
    let _guard = CancelOnDrop(cancel.clone());
    let root = root.to_path_buf();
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
            deadline,
        };
        let mut sink = |record: Record| {
            raw += git_line_bytes(&record);

            if raw > MAX_BYTES {
                cut = true;

                return Flow::Stop;
            }

            collector.accept(record)
        };
        let mut done = scan(&first, &ctx, &mut safe, &mut sink);

        if done == Done::Finished {
            done = scan(&second, &ctx, &mut safe, &mut sink);
        }

        let (files, capped) = collector.finish();

        Ok::<_, OpError>(Searched {
            files,
            capped,
            partial: cut || done == Done::TimedOut,
            indexing: false,
        })
    });

    work.await
        .map_err(|error| OpError::Persistence(format!("project search task failed: {error}")))?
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
#[path = "project-search-scan-run-tests.rs"]
mod tests;
