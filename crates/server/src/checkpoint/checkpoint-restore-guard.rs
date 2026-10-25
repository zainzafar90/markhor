use std::path::Path;

use zenro_contract::checkpoint::RestoreState;
use zenro_contract::reply::ErrorCode;

use crate::checkpoint::busy::active_run_sharing_folder;
use crate::checkpoint::restore_log::RestoreRow;
use crate::checkpoint::restore_plan::{Plan, by_path};
use crate::checkpoint::restore_tree::Entry;
use crate::checkpoint::service::Checkpoints;
use crate::op_error::OpError;

pub type Wanted = Vec<(String, Option<Entry>)>;

pub fn log_put_back(result: Result<(), OpError>) {
    if let Err(error) = result {
        tracing::error!(%error, "files could not be put back");
    }
}

pub fn replayed(row: &RestoreRow) -> Result<u64, OpError> {
    if row.state == "done" {
        return Ok(row.paths.len() as u64);
    }

    Err(OpError::invalid(format!("this restore is {}", row.state)))
}

/* only the ticked paths, and none the store has lost */
pub fn pick(plan: &Plan, paths: &[String]) -> Result<Wanted, OpError> {
    if paths.is_empty() {
        return Err(OpError::invalid("no files were chosen"));
    }

    let index = by_path(&plan.items);
    let mut wanted = Vec::new();
    let mut lost = Vec::new();

    for path in paths {
        let Some(item) = index.get(path.as_str()) else {
            return Err(OpError::invalid(format!(
                "{path} is not part of this restore"
            )));
        };

        if item.file.state == RestoreState::Unavailable {
            lost.push(path.as_str());
        }

        wanted.push((path.clone(), item.source.clone()));
    }

    if !lost.is_empty() {
        return Err(unavailable(&format!(
            "no longer available: {}",
            lost.join(", ")
        )));
    }

    Ok(wanted)
}

pub async fn refuse_if_busy(checkpoints: &Checkpoints, root: &Path) -> Result<(), OpError> {
    match active_run_sharing_folder(&checkpoints.inner.store, root).await? {
        None => Ok(()),
        Some(busy) => Err(OpError::rejected(
            ErrorCode::RunActive,
            format!("a run is active in this folder: {}", busy.title),
        )),
    }
}

pub fn unavailable(message: &str) -> OpError {
    OpError::rejected(ErrorCode::CheckpointUnavailable, message)
}
