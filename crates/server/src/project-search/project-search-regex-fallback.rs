use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::reply::ErrorCode;

use crate::op_error::OpError;
use crate::project_search::index_entry::{Entry, Index};
use crate::project_search::index_list::{ListFailed, list_paths};
use crate::project_search::index_match::Matcher;
use crate::project_search::request::SearchRequest;
use crate::project_search::run::Searched;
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

/* git grep -P needs a PCRE build; the index matcher does not */
pub async fn regex_search(root: &Path, request: &SearchRequest) -> Result<Searched, OpError> {
    let matcher = Matcher::new(request)?;
    let listed = list_paths(root).await.map_err(|error| match error {
        ListFailed::TooLarge | ListFailed::TimedOut => {
            OpError::rejected(ErrorCode::Unsupported, error.to_string())
        }
        ListFailed::Tool(reason) => {
            OpError::rejected(ErrorCode::GitFailed, format!("cannot list files: {reason}"))
        }
    })?;
    let entries = listed.into_iter().map(unloaded).collect();
    let within = request
        .within
        .as_ref()
        .map(|path| path.to_string_lossy().into_owned());
    let first = Arc::new(Index::new(entries, Duration::ZERO));

    scan_indexes(
        root,
        within,
        matcher,
        first,
        Index::new(Vec::new(), Duration::ZERO),
    )
    .await
}
