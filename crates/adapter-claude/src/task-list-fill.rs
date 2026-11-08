/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
use std::collections::HashSet;

use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;

use crate::task_store::TaskStore;

const TASK_LIST: &str = "TaskList";

/* a TaskList result the server cannot read is read from Claude's files */
#[derive(Debug, Default)]
pub struct TaskListFill {
    store: Option<TaskStore>,
    open: HashSet<String>,
}

impl TaskListFill {
    pub fn new(store: TaskStore) -> Self {
        Self {
            store: Some(store),
            open: HashSet::new(),
        }
    }

    pub fn apply(&mut self, events: Vec<AdapterEvent>) -> Vec<AdapterEvent> {
        events.into_iter().map(|event| self.one(event)).collect()
    }

    fn one(&mut self, event: AdapterEvent) -> AdapterEvent {
        match event {
            AdapterEvent::ToolCall {
                tool_id,
                name,
                input,
            } => {
                if name == TASK_LIST {
                    self.open.insert(tool_id.clone());
                }

                AdapterEvent::ToolCall {
                    tool_id,
                    name,
                    input,
                }
            }
            AdapterEvent::ToolResult {
                tool_id,
                is_error,
                output,
            } => {
                let asked = self.open.remove(&tool_id);
                let output = match asked && !is_error && !readable(&output) {
                    true => self.stored().unwrap_or(output),
                    false => output,
                };

                AdapterEvent::ToolResult {
                    tool_id,
                    is_error,
                    output,
                }
            }
            other => other,
        }
    }

    fn stored(&self) -> Option<String> {
        self.store.as_ref().and_then(TaskStore::list_json)
    }
}

/* structured, "No tasks found" or "#1 [pending] x" lines */
fn readable(output: &str) -> bool {
    if let Ok(value) = serde_json::from_str::<Value>(output) {
        return value.get("tasks").is_some_and(Value::is_array);
    }

    output.trim() == "No tasks found" || output.lines().any(|line| line.trim().starts_with('#'))
}
