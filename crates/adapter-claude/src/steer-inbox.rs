use std::collections::HashSet;

use tokio::sync::mpsc;
use zenro_contract::adapter::AdapterEvent;
use zenro_contract::turn_input::SteerInput;

/* steers from the server, and what they interrupt */
#[derive(Debug, Default)]
pub struct SteerInbox {
    receiver: Option<mpsc::Receiver<SteerInput>>,
    /* top-level tool calls without a result */
    open_tools: HashSet<String>,
}

impl SteerInbox {
    pub fn listen(&mut self, receiver: mpsc::Receiver<SteerInput>) {
        self.receiver = Some(receiver);
    }

    pub fn listening(&self) -> bool {
        self.receiver.is_some()
    }

    pub async fn next(&mut self) -> Option<SteerInput> {
        match self.receiver.as_mut() {
            Some(receiver) => receiver.recv().await,
            None => std::future::pending().await,
        }
    }

    pub fn close(&mut self) {
        self.receiver = None;
    }

    /* now would abort a running tool */
    pub fn can_interrupt(&self) -> bool {
        self.open_tools.is_empty()
    }

    pub fn track_tools(&mut self, events: &[AdapterEvent]) {
        for event in events {
            match event {
                AdapterEvent::ToolCall { tool_id, .. } => {
                    self.open_tools.insert(tool_id.clone());
                }
                AdapterEvent::ToolResult { tool_id, .. } => {
                    self.open_tools.remove(tool_id);
                }
                _ => {}
            }
        }
    }

    /* a result closes every call */
    pub fn tools_done(&mut self) {
        self.open_tools.clear();
    }
}
