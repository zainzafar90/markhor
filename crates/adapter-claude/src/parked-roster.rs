use markhor_contract::adapter::AdapterNote;
use markhor_contract::background_task::{BackgroundTask, BackgroundTaskKind};
use serde_json::Value;

use crate::parked_observe::WakeReplies;

/* unknown kinds are commands */
pub fn roster_of(tasks: &[Value]) -> Vec<BackgroundTask> {
    tasks
        .iter()
        .enumerate()
        .map(|(index, task)| BackgroundTask {
            id: text_of(task, "task_id").map_or_else(|| format!("task-{index}"), str::to_owned),
            kind: kind_of(text_of(task, "task_type").unwrap_or_default()),
            description: text_of(task, "description").unwrap_or_default().to_owned(),
        })
        .collect()
}

fn text_of<'a>(task: &'a Value, key: &str) -> Option<&'a str> {
    task.get(key)
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
}

fn kind_of(task_type: &str) -> BackgroundTaskKind {
    match task_type {
        "local_agent" => BackgroundTaskKind::Agent,
        _ => BackgroundTaskKind::Command,
    }
}

impl WakeReplies {
    pub async fn announce(&self, tasks: &[BackgroundTask], awake: bool) {
        self.tell_tasks(tasks.to_vec()).await;
        self.tell_awake(awake).await;
    }

    pub async fn tell_tasks(&self, tasks: Vec<BackgroundTask>) {
        self.tell(AdapterNote::BackgroundTasks {
            conversation_id: self.conversation_id,
            tasks,
        })
        .await;
    }

    pub async fn tell_wakeup(&self, due_ms: Option<u64>) {
        self.tell(AdapterNote::Wakeup {
            conversation_id: self.conversation_id,
            due_ms,
        })
        .await;
    }

    pub async fn tell_awake(&self, awake: bool) {
        self.tell(AdapterNote::Awake {
            conversation_id: self.conversation_id,
            awake,
        })
        .await;
    }

    async fn tell(&self, note: AdapterNote) {
        let Some(notes) = &self.notes else {
            return;
        };

        if notes.send(note).await.is_err() {
            tracing::warn!(conversation_id = %self.conversation_id, "parked note had no listener");
        }
    }
}

#[cfg(test)]
#[path = "parked-roster-tests.rs"]
mod tests;
