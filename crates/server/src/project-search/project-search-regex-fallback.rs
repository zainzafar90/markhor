use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;
use crate::project_search::index_entry::{Entry, Index};
use crate::project_search::index_list::{ListFailed, list_scoped};
use crate::project_search::index_match::Matcher;
use crate::project_search::request::SearchRequest;
use crate::project_search::run::{Searched, TIMEOUT, unfinished};
use crate::project_search::scan_run::scan_indexes;

/* files are read from disk one by one, never held */
fn unloaded(path: String) -> Entry {
    Entry {
        path: path.into(),
        size: 0,
        modified: None,
        text: None,
    }
}

fn list_error(error: ListFailed) -> OpError {
    match error {
        ListFailed::Tool(reason) => {
            OpError::rejected(ErrorCode::GitFailed, format!("cannot list files: {reason}"))
        }
        other => OpError::rejected(ErrorCode::Unsupported, other.to_string()),
    }
}

/* git grep -P needs a PCRE build; the index matcher does not */
pub async fn regex_search(root: &Path, request: &SearchRequest) -> Result<Searched, OpError> {
    let matcher = Matcher::new(request)?;
    let deadline = Instant::now() + TIMEOUT;
    let within = request
        .within
        .as_ref()
        .map(|path| path.to_string_lossy().into_owned());
    let listing = list_scoped(root, within.as_deref());
    let listed = match tokio::time::timeout(TIMEOUT, listing).await {
        Ok(Ok(listed)) => listed,
        Ok(Err(ListFailed::TimedOut)) | Err(_) => return Ok(unfinished()),
        Ok(Err(error)) => return Err(list_error(error)),
    };
    let entries = listed.into_iter().map(unloaded).collect();
    let first = Arc::new(Index::new(entries, Duration::ZERO));

    scan_indexes(
        root,
        within,
        matcher,
        first,
        Index::new(Vec::new(), Duration::ZERO),
        deadline,
    )
    .await
}
