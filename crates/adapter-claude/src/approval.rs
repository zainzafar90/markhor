use std::collections::HashMap;

use serde_json::Value;
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision};

use crate::control::{ControlRequest, allow_line, deny_line, error_line};
use crate::summary::approval_summary;

pub const DENIED: &str = "Denied in Zenro";
pub const NO_QUESTIONS: &str = "Zenro can't answer questions yet";

pub enum Reaction {
    Ask(AdapterEvent),
    Reply(String),
}

#[derive(Default)]
pub struct Approvals {
    pending: HashMap<String, Value>,
}

impl Approvals {
    pub fn is_pending(&self) -> bool {
        !self.pending.is_empty()
    }

    pub fn on_request(&mut self, control: ControlRequest) -> Reaction {
        let ControlRequest {
            request_id,
            request,
        } = control;

        if request.subtype != "can_use_tool" {
            tracing::debug!(subtype = %request.subtype, "refused claude control request");

            return Reaction::Reply(error_line(&request_id, NO_QUESTIONS));
        }

        if request.tool_name == "AskUserQuestion" {
            return Reaction::Reply(deny_line(&request_id, NO_QUESTIONS));
        }

        let summary = approval_summary(&request.tool_name, &request.input);

        self.pending.insert(request_id.clone(), request.input);

        Reaction::Ask(AdapterEvent::ApprovalRequested {
            native_id: request_id,
            tool_name: request.tool_name,
            summary,
        })
    }

    pub fn decide(&mut self, decision: ApprovalDecision) -> Option<String> {
        let Some(input) = self.pending.remove(&decision.native_id) else {
            tracing::debug!(native_id = %decision.native_id, "ignored decision for unknown approval");

            return None;
        };

        if decision.allow {
            return Some(allow_line(&decision.native_id, input));
        }

        Some(deny_line(&decision.native_id, DENIED))
    }

    pub fn deny_all(&mut self) -> Vec<String> {
        self.pending
            .drain()
            .map(|(native_id, _)| deny_line(&native_id, DENIED))
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(subtype: &str, tool_name: &str) -> ControlRequest {
        serde_json::from_value(serde_json::json!({
            "request_id": "r1",
            "request": { "subtype": subtype, "tool_name": tool_name, "input": { "command": "ls" } },
        }))
        .unwrap()
    }

    fn decision(native_id: &str, allow: bool) -> ApprovalDecision {
        ApprovalDecision {
            native_id: native_id.to_owned(),
            allow,
        }
    }

    #[test]
    fn a_tool_request_waits_until_decided_once() {
        let mut approvals = Approvals::default();

        assert!(matches!(
            approvals.on_request(request("can_use_tool", "Bash")),
            Reaction::Ask(AdapterEvent::ApprovalRequested { .. })
        ));
        assert!(approvals.is_pending());
        assert!(approvals.decide(decision("other", true)).is_none());
        assert!(approvals.decide(decision("r1", true)).is_some());
        assert!(approvals.decide(decision("r1", false)).is_none());
        assert!(!approvals.is_pending());
    }

    #[test]
    fn questions_are_refused_without_waiting() {
        let mut approvals = Approvals::default();

        let ask = approvals.on_request(request("can_use_tool", "AskUserQuestion"));
        let other = approvals.on_request(request("elicitation", ""));

        assert!(matches!(ask, Reaction::Reply(line) if line.contains(NO_QUESTIONS)));
        assert!(matches!(other, Reaction::Reply(line) if line.contains(r#""subtype":"error""#)));
        assert!(!approvals.is_pending());
    }
}
