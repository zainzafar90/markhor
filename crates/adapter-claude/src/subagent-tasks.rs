/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
use std::collections::{HashMap, HashSet};

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};

use crate::content::tool_output;
use crate::task_frame::TaskFields;
use crate::wire::{MessageFrame, SystemFrame};

/* sub-agents share the parent's task list */
const SHARED_TASK_TOOLS: [&str; 3] = ["TaskCreate", "TaskUpdate", "TaskList"];

const MAX_CHILD_TOOLS: usize = 512;
const MAX_LABEL: usize = 80;

/* the only sub-agent traffic the parent sees */
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SubagentTasks {
    open: HashSet<String>,
    /* running agent task ids; late progress cannot reopen */
    agents: HashSet<String>,
    labels: HashMap<String, String>,
    children: HashMap<String, String>,
}

impl SubagentTasks {
    pub fn lifecycle(&mut self, system: &SystemFrame) -> Vec<AdapterEvent> {
        let task = &system.task;
        let status = match system.subtype.as_str() {
            "task_started" if task.task_type == "local_agent" => {
                self.agents.insert(task.task_id.clone());
                self.remember_label(task);

                SubagentStatus::Running
            }
            "task_progress" if self.agents.contains(&task.task_id) => SubagentStatus::Running,
            "task_notification" if self.agents.remove(&task.task_id) => ended_status(&task.status),
            _ => return Vec::new(),
        };

        vec![AdapterEvent::Subagent(update(task, status))]
    }

    /* parked: no turn state; the server drops non-agents */
    pub fn parked(system: &SystemFrame) -> Option<SubagentUpdate> {
        let task = &system.task;
        let status = match system.subtype.as_str() {
            "task_progress" => SubagentStatus::Running,
            "task_notification" => ended_status(&task.status),
            _ => return None,
        };

        Some(update(task, status))
    }

    fn remember_label(&mut self, task: &TaskFields) {
        let label = clipped_label(task.description.trim());

        if label.is_empty() {
            return;
        }

        self.labels.insert(task.tool_use_id.clone(), label.clone());
        self.labels.insert(task.task_id.clone(), label);
    }

    pub fn origin(&self, tool_use_id: &str, agent_id: &str) -> Option<String> {
        let parent = self.children.get(tool_use_id);

        parent
            .and_then(|parent| self.labels.get(parent))
            .or_else(|| self.labels.get(agent_id).filter(|_| !agent_id.is_empty()))
            .cloned()
    }

    pub fn calls(&mut self, message: &MessageFrame) -> Vec<AdapterEvent> {
        if let Some(parent) = &message.parent_tool_use_id {
            self.note_children(parent, message);
        }

        message
            .message
            .blocks()
            .into_iter()
            .filter(|block| {
                block.kind == "tool_use" && SHARED_TASK_TOOLS.contains(&block.name.as_str())
            })
            .map(|block| {
                self.open.insert(block.id.clone());

                AdapterEvent::ToolCall {
                    tool_id: block.id,
                    name: block.name,
                    input: block.input.to_string(),
                }
            })
            .collect()
    }

    fn note_children(&mut self, parent: &str, message: &MessageFrame) {
        for block in message.message.blocks() {
            if block.kind == "tool_use" && self.children.len() < MAX_CHILD_TOOLS {
                self.children.insert(block.id, parent.to_owned());
            }
        }
    }

    pub fn results(&mut self, message: &MessageFrame) -> Vec<AdapterEvent> {
        message
            .message
            .blocks()
            .into_iter()
            .filter(|block| block.kind == "tool_result" && self.open.remove(&block.tool_use_id))
            .map(|block| AdapterEvent::ToolResult {
                output: tool_output(&block.content),
                tool_id: block.tool_use_id,
                is_error: block.is_error.unwrap_or(false),
            })
            .collect()
    }
}

/* the server masks a secret cut here */
pub(crate) fn clipped_label(text: &str) -> String {
    let mut chars = text.chars();
    let mut label: String = chars.by_ref().take(MAX_LABEL).collect();

    if chars.next().is_some() {
        label.push('…');
    }

    label
}

fn ended_status(status: &str) -> SubagentStatus {
    match status {
        "completed" => SubagentStatus::Completed,
        "stopped" => SubagentStatus::Stopped,
        _ => SubagentStatus::Failed,
    }
}

fn update(task: &TaskFields, status: SubagentStatus) -> SubagentUpdate {
    SubagentUpdate {
        tool_id: task.tool_use_id.clone(),
        task_id: task.task_id.clone(),
        status,
        description: task.description.clone(),
        summary: task.summary.clone(),
        last_tool: task.last_tool_name.clone(),
        tool_uses: task.usage.tool_uses,
        total_tokens: task.usage.total_tokens,
    }
}
