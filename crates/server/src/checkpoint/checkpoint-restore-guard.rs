use std::path::Path;

use markhor_contract::checkpoint::{RestoreSelection, RestoreState};
use markhor_contract::reply::ErrorCode;

use crate::checkpoint::error::checkpoint_unavailable;
use crate::checkpoint::restore_log::RestoreRow;
use crate::checkpoint::restore_plan::{Plan, PlanItem};
use crate::checkpoint::restore_tree::Entry;
use crate::checkpoint::service::Checkpoints;
use crate::dispatch::folder_identity::folder_identity;
use crate::dispatch::folder_locks::FolderGuard;
use crate::dispatch::folder_run_active::{run_active_sharing_folder, shares_folder};
use crate::op_error::OpError;
use crate::sync::poison_lock::lock;

pub type Wanted = Vec<(String, Option<Entry>)>;

impl Checkpoints {
    pub(super) fn retain_repair_guard(&self, guard: FolderGuard) {
        lock(&self.inner.repairs).push(guard);
    }

    pub(super) async fn hold_folder(&self, root: &Path) -> Result<FolderGuard, OpError> {
        let folder = root
            .to_str()
            .ok_or_else(|| checkpoint_unavailable("folder is not utf-8"))?;

        self.inner
            .folders
            .acquire_for_queue(folder, std::time::Duration::from_secs(30), || {
                checkpoint_unavailable("another operation still holds this folder")
            })
            .await
    }

    /* a failed repair still holds it */
    pub fn repair_blocked(&self, folder: &str) -> Result<bool, OpError> {
        let identity = folder_identity(Path::new(folder))?;

        Ok(lock(&self.inner.repairs)
            .iter()
            .any(|guard| shares_folder(guard.folder(), &identity)))
    }

    /* active run here, in a parent, or child */
    pub(super) async fn folder_busy(&self, root: &Path) -> Result<bool, OpError> {
        let folder = root.to_path_buf();

        self.inner
            .store
            .read(move |conn| run_active_sharing_folder(conn, &folder))
            .await
    }
}

pub fn replayed(row: &RestoreRow) -> Result<u64, OpError> {
    if row.state == "done" {
        return Ok(row.paths.len() as u64);
    }

    Err(OpError::invalid(format!("this restore is {}", row.state)))
}

/* only ticked paths, none the store has lost */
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
            return Err(checkpoint_unavailable(
                "a selected file changed; preview it again before confirming",
            ));
        }

        if item.file.state == RestoreState::Unavailable {
            lost.push(path.as_str());
        }

        wanted.push((path.clone(), item.source.clone()));
    }

    if !lost.is_empty() {
        return Err(checkpoint_unavailable(&format!(
            "no longer available: {}",
            lost.join(", ")
        )));
    }

    Ok(wanted)
}

pub async fn refuse_if_busy(checkpoints: &Checkpoints, root: &Path) -> Result<(), OpError> {
    if checkpoints.folder_busy(root).await? {
        return Err(OpError::rejected(
            ErrorCode::RunActive,
            "a run is active in this folder",
        ));
    }

    Ok(())
}
