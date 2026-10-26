use serde::{Deserialize, Serialize};

use crate::ids::{CommandId, ConversationId, EnvironmentId, ScheduleRunId, ScheduleTaskId};

/* done and failed wait for the turn to end */
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ScheduleRunState {
    Pending,
    Queued,
    Running,
    Done,
    Failed,
    Skipped,
    Missed,
}

impl ScheduleRunState {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Queued => "queued",
            Self::Running => "running",
            Self::Done => "done",
            Self::Failed => "failed",
            Self::Skipped => "skipped",
            Self::Missed => "missed",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [
            Self::Pending,
            Self::Queued,
            Self::Running,
            Self::Done,
            Self::Failed,
            Self::Skipped,
            Self::Missed,
        ]
        .into_iter()
        .find(|state| state.as_str() == text)
    }

    pub fn is_open(self) -> bool {
        matches!(self, Self::Pending | Self::Queued | Self::Running)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleRunView {
    pub run_id: ScheduleRunId,
    pub task_id: ScheduleTaskId,
    pub due_at: String,
    pub state: ScheduleRunState,
    /* skipped, missed and failed say why */
    pub reason: Option<String>,
    pub conversation_id: Option<ConversationId>,
    pub command_id: Option<CommandId>,
    pub ended_at: Option<String>,
}

/* newest first; 1,000 kept per task */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleRunList {
    pub environment_id: EnvironmentId,
    pub task_id: ScheduleTaskId,
    pub runs: Vec<ScheduleRunView>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScheduleRunReply {
    pub environment_id: EnvironmentId,
    pub run: ScheduleRunView,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn states_parse_back_from_their_stored_names() {
        for text in [
            "pending", "queued", "running", "done", "failed", "skipped", "missed",
        ] {
            let state = ScheduleRunState::parse(text);

            assert_eq!(state.map(ScheduleRunState::as_str), Some(text));
        }

        assert_eq!(ScheduleRunState::parse("succeeded"), None);
    }

    #[test]
    fn only_unfinished_states_are_open() {
        assert!(ScheduleRunState::Running.is_open());
        assert!(!ScheduleRunState::Done.is_open());
        assert!(!ScheduleRunState::Missed.is_open());
    }
}
