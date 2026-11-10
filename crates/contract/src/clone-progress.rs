use serde::{Deserialize, Serialize};

use crate::ids::ProjectId;

/* sse event name; never journaled */
pub const CLONE_PROGRESS_EVENT: &str = "project.clone_progress";

/* git's own latest phase of a running clone */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CloneProgress {
    pub project_id: ProjectId,
    pub phase: String,
    pub percent: Option<u8>,
}
