/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
use std::collections::HashSet;

use markhor_contract::adapter::AdapterEvent;
use markhor_contract::subagent_update::{SubagentStatus, SubagentUpdate};

use crate::content::tool_output;
use crate::task_frame::TaskFields;
use crate::wire::{MessageFrame, SystemFrame};

/* sub-agents share the parent's task list */
const SHARED_TASK_TOOLS: [&str; 3] = ["TaskCreate", "TaskUpdate", "TaskList"];

/* the only sub-agent traffic the parent sees */
#[derive(Debug, Default)]
pub struct SubagentTasks {
    open: HashSet<String>,
    /* running agent task ids; late progress cannot reopen */
    agents: HashSet<String>,
}

impl SubagentTasks {
    pub fn lifecycle(&mut self, system: &SystemFrame) -> Vec<AdapterEvent> {
        let task = &system.task;
        let status = match system.subtype.as_str() {
            "task_started" if task.task_type == "local_agent" => {
                self.agents.insert(task.task_id.clone());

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

    pub fn calls(&mut self, message: &MessageFrame) -> Vec<AdapterEvent> {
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
