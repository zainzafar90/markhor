use std::path::Path;

use zenro_contract::checkpoint::{RestoreSelection, RestoreState};
use zenro_contract::reply::ErrorCode;

use crate::checkpoint::restore_log::RestoreRow;
use crate::checkpoint::restore_plan::{Plan, PlanItem};
use crate::checkpoint::restore_tree::Entry;
use crate::checkpoint::service::Checkpoints;
use crate::dispatch::folder_locks::FolderGuard;
use crate::dispatch::folder_run_active::run_active_sharing_folder;
use crate::op_error::OpError;

pub type Wanted = Vec<(String, Option<Entry>)>;

impl Checkpoints {
    pub(super) fn retain_repair_guard(&self, guard: FolderGuard) {
        match self.inner.repairs.lock() {
            Ok(mut guards) => guards.push(guard),
            Err(poisoned) => poisoned.into_inner().push(guard),
        }
    }

    pub(super) async fn hold_folder(&self, root: &Path) -> Result<FolderGuard, OpError> {
        let folder = root
            .to_str()
            .ok_or_else(|| unavailable("folder is not utf-8"))?;

        self.inner
            .folders
            .acquire(folder, std::time::Duration::from_secs(30))
            .await?
            .ok_or_else(|| unavailable("another operation still holds this folder"))
    }
}

pub fn replayed(row: &RestoreRow) -> Result<u64, OpError> {
    if row.state == "done" {
        return Ok(row.paths.len() as u64);
    }

    Err(OpError::invalid(format!("this restore is {}", row.state)))
}

/* only the ticked paths, and none the store has lost */
pub fn pick(plan: &Plan, paths: &[RestoreSelection]) -> Result<Wanted, OpError> {
    if paths.is_empty() {
        return Err(OpError::invalid("no files were chosen"));
    }

    let index: std::collections::HashMap<&str, &PlanItem> = plan
        .items
        .iter()
        .map(|item| (item.file.path.as_str(), item))
        .collect();
    let mut wanted = Vec::new();
    let mut lost = Vec::new();

    for selected in paths {
        let path = &selected.path;
        let Some(item) = index.get(path.as_str()) else {
            return Err(OpError::invalid(format!(
                "{path} is not part of this restore"
            )));
        };

        if selected.identity != item.file.identity {
            return Err(unavailable(
                "a selected file changed; preview it again before confirming",
            ));
        }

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
    let folder = root.to_path_buf();
    let busy = checkpoints
        .inner
        .store
        .read(move |conn| run_active_sharing_folder(conn, &folder))
        .await?;

    if busy {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "a run is active in this folder",
        ));
    }

    Ok(())
}

pub fn unavailable(message: &str) -> OpError {
    OpError::rejected(ErrorCode::CheckpointUnavailable, message)
}
