use markhor_contract::background_task::{
    BackgroundTask, BackgroundTaskKind, BackgroundTasksUpdate,
};
use markhor_contract::block::ConversationSummary;

use crate::ffi::ffi_records_chat::{TaskKind, TaskLine};
use crate::ffi::ffi_records_inbox::CardStatus;

/* last live event for a chat; never journaled */
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LiveTasks {
    pub awake: bool,
    pub tasks: Vec<BackgroundTask>,
    pub total: u32,
}

fn count_of(tasks: &[BackgroundTask]) -> u32 {
    u32::try_from(tasks.len()).unwrap_or(u32::MAX)
}

impl From<BackgroundTasksUpdate> for LiveTasks {
    fn from(update: BackgroundTasksUpdate) -> Self {
        Self {
            awake: update.awake,
            total: update.total.max(count_of(&update.tasks)),
            tasks: update.tasks,
        }
    }
}

/* the live event is newer than the summary it replaces */
pub fn tasks_of(chat: &ConversationSummary, live: Option<&LiveTasks>) -> (Vec<TaskLine>, u32) {
    if let Some(live) = live {
        return (lines_of(&live.tasks), live.total);
    }

    (
        lines_of(&chat.background_tasks),
        chat.background_task_count
            .max(count_of(&chat.background_tasks)),
    )
}

fn lines_of(tasks: &[BackgroundTask]) -> Vec<TaskLine> {
    tasks
        .iter()
        .map(|task| TaskLine {
            id: task.id.clone(),
            kind: match task.kind {
                BackgroundTaskKind::Command => TaskKind::Command,
                BackgroundTaskKind::Agent => TaskKind::Agent,
            },
            description: task.description.clone(),
        })
        .collect()
}

/* an agent acting on its own is working */
pub fn status_when_awake(status: CardStatus, live: Option<&LiveTasks>) -> CardStatus {
    let awake = live.is_some_and(|live| live.awake);

    match status {
        CardStatus::Idle | CardStatus::Done if awake => CardStatus::Working,
        other => other,
    }
}

#[cfg(test)]
#[path = "inbox-background-tests.rs"]
mod tests;
