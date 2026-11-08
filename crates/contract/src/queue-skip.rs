use serde::{Deserialize, Serialize};

/* why queued sends are not starting */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum QueueSkipReason {
    /* another operation holds the folder */
    FolderBusy,
    /* a failed restore repair keeps it blocked */
    RestoreBlocked,
}
