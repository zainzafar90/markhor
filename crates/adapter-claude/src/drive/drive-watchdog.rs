use markhor_contract::adapter::AdapterEvent;
use tokio::time::Instant;

use super::Driver;

impl Driver {
    pub(super) fn watchdog_armed(&self) -> bool {
        !self.waiting_wake
            && !self.facts.interrupted
            && !self.approvals.is_pending()
            && self.open_tools.is_empty()
    }

    /* a running tool may be silent for long */
    pub(super) fn track_tools(&mut self, events: &[AdapterEvent]) {
        self.agent_calls.track(events);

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

    fn silence_only(&self) -> bool {
        self.warm || self.normalizer.saw_init()
    }

    pub(super) fn watchdog_deadline(&self) -> Instant {
        if let Some(settle) = self.steering.settle(self.carry.reports_lifecycle) {
            return self.last_output + settle;
        }

        if self.silence_only() {
            return self.last_output + self.timeouts.silence;
        }

        self.started + self.timeouts.init
    }

    pub(super) fn watchdog_reason(&self) -> String {
        if self.silence_only() {
            return format!("no output for {:?}", self.timeouts.silence);
        }

        format!("no init frame within {:?}", self.timeouts.init)
    }
}
