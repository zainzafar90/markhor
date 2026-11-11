use std::collections::HashSet;

use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;

use super::Driver;
use crate::launch::SUBAGENT_TOOLS;
use crate::wire::Frame;
use crate::wire_control::{background_request_line, stop_task_request_line};

/* ported from T3 Code (MIT): apps/server/src/orchestration-v2/Adapters/ClaudeAdapterV2.ts */
#[derive(Debug, Default)]
pub struct AgentCalls {
    /* foreground sub-agent calls still open */
    foreground: HashSet<String>,
    /* asked to move; their result is still due */
    moved: HashSet<String>,
}

impl AgentCalls {
    pub fn track(&mut self, events: &[AdapterEvent]) {
        for event in events {
            match event {
                AdapterEvent::ToolCall {
                    tool_id,
                    name,
                    input,
                } if is_foreground_agent(name, input) => {
                    self.foreground.insert(tool_id.clone());
                }
                AdapterEvent::ToolResult { tool_id, .. } => {
                    self.foreground.remove(tool_id);
                    self.moved.remove(tool_id);
                }
                _ => {}
            }
        }
    }

    fn take_foreground(&mut self) -> Vec<String> {
        let calls: Vec<String> = self.foreground.drain().collect();

        self.moved.extend(calls.iter().cloned());

        calls
    }

    fn only_agents(&self, open: &HashSet<String>) -> bool {
        open.iter()
            .all(|id| self.foreground.contains(id) || self.moved.contains(id))
    }
}

fn is_foreground_agent(name: &str, input: &str) -> bool {
    let background = serde_json::from_str::<Value>(input)
        .ok()
        .and_then(|input| input.get("run_in_background").and_then(Value::as_bool))
        .unwrap_or(false);

    SUBAGENT_TOOLS.contains(&name) && !background
}

impl Driver {
    /* true: only sub-agents open, now backgrounded */
    pub(super) fn background_agents_for_steer(&mut self) -> bool {
        if !self.agent_calls.only_agents(&self.open_tools) {
            return false;
        }

        for tool_id in self.agent_calls.take_foreground() {
            let request_id = format!("markhor-background-{tool_id}");

            self.stdin
                .send(background_request_line(&request_id, &tool_id));
        }

        true
    }

    /* None: the stop channel closed */
    pub(super) fn on_stop_task(&mut self, task: Option<String>) {
        let Some(task_id) = task else { return };

        let request_id = format!("{STOP_PREFIX}{task_id}");

        self.stdin
            .send(stop_task_request_line(&request_id, &task_id));
    }
}

const STOP_PREFIX: &str = "markhor-stop-";

pub(super) fn log_refused_stop(frame: &Frame) {
    let Frame::ControlResponse(response) = frame else {
        return;
    };

    if let Some(error) = response
        .failure()
        .filter(|_| response.request_id().starts_with(STOP_PREFIX))
    {
        tracing::warn!(%error, "claude refused to stop a sub-agent");
    }
}
