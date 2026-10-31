use markhor_contract::worktree::{WorktreeKind, WorktreeState};

use crate::op_error::OpError;

pub fn kind_text(kind: WorktreeKind) -> &'static str {
    match kind {
        WorktreeKind::Folder => "folder",
        WorktreeKind::Branch => "branch",
    }
}

pub fn state_text(state: WorktreeState) -> &'static str {
    match state {
        WorktreeState::Active => "active",
        WorktreeState::Merged => "merged",
        WorktreeState::Abandoned => "abandoned",
        WorktreeState::Removed => "removed",
    }
}

pub fn parse_kind(text: &str) -> Result<WorktreeKind, OpError> {
    match text {
        "folder" => Ok(WorktreeKind::Folder),
        "branch" => Ok(WorktreeKind::Branch),
        other => Err(OpError::Persistence(format!(
            "unknown worktree kind {other}"
        ))),
    }
}

pub fn parse_state(text: &str) -> Result<WorktreeState, OpError> {
    match text {
        "active" => Ok(WorktreeState::Active),
        "merged" => Ok(WorktreeState::Merged),
        "abandoned" => Ok(WorktreeState::Abandoned),
        "removed" => Ok(WorktreeState::Removed),
        other => Err(OpError::Persistence(format!(
            "unknown worktree state {other}"
        ))),
    }
}
