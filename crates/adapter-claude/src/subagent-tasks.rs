use std::collections::HashSet;

use markhor_contract::adapter::AdapterEvent;

use crate::content::tool_output;
use crate::wire::MessageFrame;

/* sub-agents share the parent's task list */
const SHARED_TASK_TOOLS: [&str; 3] = ["TaskCreate", "TaskUpdate", "TaskList"];

/* the only sub-agent traffic the parent sees */
#[derive(Debug, Default)]
pub struct SubagentTasks {
    open: HashSet<String>,
}

impl SubagentTasks {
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
