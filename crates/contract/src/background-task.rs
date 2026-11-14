use serde::{Deserialize, Serialize};

use crate::harness::Harness;
use crate::ids::{ConversationId, EnvironmentId};

/* sse event name; never journaled */
pub const BACKGROUND_TASKS_EVENT: &str = "conversation.background_tasks";

pub const MAX_LISTED_TASKS: usize = 20;

pub const MAX_DESCRIPTION_CHARS: usize = 200;

/* the agent's own wake-up, listed after its tasks */
pub const WAKEUP_TASK_ID: &str = "scheduled-wakeup";

pub const WAKEUP_DESCRIPTION: &str = "Scheduled wake-up";

/* a wake-up still counts this long past its time */
pub const WAKEUP_GRACE_MS: u64 = 5 * 60 * 1000;

pub fn wakeup_pending(due_ms: u64, now_ms: u64) -> bool {
    now_ms < due_ms.saturating_add(WAKEUP_GRACE_MS)
}

pub fn wakeup_task() -> BackgroundTask {
    BackgroundTask {
        id: WAKEUP_TASK_ID.to_owned(),
        kind: BackgroundTaskKind::Command,
        description: WAKEUP_DESCRIPTION.to_owned(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum BackgroundTaskKind {
    Command,
    Agent,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackgroundTask {
    pub id: String,
    pub kind: BackgroundTaskKind,
    pub description: String,
}

impl BackgroundTask {
    pub fn clipped(mut self) -> Self {
        if let Some((end, _)) = self.description.char_indices().nth(MAX_DESCRIPTION_CHARS) {
            self.description.truncate(end);
        }

        self
    }
}

pub fn capped(tasks: &[BackgroundTask]) -> (Vec<BackgroundTask>, u32) {
    let total = u32::try_from(tasks.len()).unwrap_or(u32::MAX);
    let listed = tasks.iter().take(MAX_LISTED_TASKS).cloned().collect();

    (listed, total)
}

pub type BackgroundPoll =
    std::pin::Pin<Box<dyn std::future::Future<Output = Vec<ChatTasks>> + Send>>;

pub type ChatTasks = (ConversationId, Vec<BackgroundTask>);

pub fn polled() -> BackgroundPoll {
    Box::pin(std::future::ready(Vec::new()))
}

/* awake reads as Working */
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackgroundTasksUpdate {
    pub conversation_id: ConversationId,
    pub awake: bool,
    pub tasks: Vec<BackgroundTask>,
    pub total: u32,
}

impl BackgroundTasksUpdate {
    pub fn new(conversation_id: ConversationId, awake: bool, tasks: &[BackgroundTask]) -> Self {
        let (tasks, total) = capped(tasks);

        Self {
            conversation_id,
            awake,
            tasks,
            total,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ShowBackgroundTasks {
    pub claude: bool,
    pub codex: bool,
    pub opencode: bool,
}

impl Default for ShowBackgroundTasks {
    fn default() -> Self {
        Self {
            claude: true,
            codex: true,
            opencode: true,
        }
    }
}

impl ShowBackgroundTasks {
    pub fn shows(self, harness: Harness) -> bool {
        match harness {
            Harness::Claude => self.claude,
            Harness::Codex => self.codex,
            Harness::Opencode => self.opencode,
            Harness::Pi | Harness::Cursor | Harness::Acp | Harness::Fake => true,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BackgroundTasksReply {
    pub environment_id: EnvironmentId,
    pub claude: bool,
    pub codex: bool,
    pub opencode: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn task(id: usize) -> BackgroundTask {
        BackgroundTask {
            id: format!("t{id}"),
            kind: BackgroundTaskKind::Command,
            description: format!("job {id}"),
        }
    }

    #[test]
    fn more_than_twenty_tasks_list_twenty_and_count_all() {
        let tasks: Vec<BackgroundTask> = (0..23).map(task).collect();
        let (listed, total) = capped(&tasks);

        assert_eq!(listed.len(), MAX_LISTED_TASKS);
        assert_eq!(listed[0], tasks[0]);
        assert_eq!(total, 23);
    }

    #[test]
    fn a_long_description_is_clipped_on_a_character_boundary() {
        let long = BackgroundTask {
            description: "é".repeat(MAX_DESCRIPTION_CHARS + 5),
            ..task(1)
        };

        assert_eq!(
            long.clipped().description.chars().count(),
            MAX_DESCRIPTION_CHARS
        );
    }

    #[test]
    fn a_wakeup_counts_until_its_time_plus_the_grace() {
        let due = 1_000_000;

        assert!(wakeup_pending(due, due - 1));
        assert!(wakeup_pending(due, due + WAKEUP_GRACE_MS - 1));
        assert!(!wakeup_pending(due, due + WAKEUP_GRACE_MS));
    }

    #[test]
    fn every_agent_shows_by_default_and_a_switch_turns_one_off() {
        let off = ShowBackgroundTasks {
            codex: false,
            ..ShowBackgroundTasks::default()
        };

        assert!(off.shows(Harness::Claude));
        assert!(!off.shows(Harness::Codex));
        assert!(off.shows(Harness::Opencode));
    }
}
