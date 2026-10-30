use std::collections::HashMap;

use markhor_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer};
use markhor_contract::question::AgentQuestion;
use serde_json::Value;

use crate::control::{ControlRequest, allow_line, deny_line, error_line};
use crate::question::{answered_input, parse_questions};
use crate::reference::{ReferenceGuard, denial};
use crate::summary::approval_summary;

pub const DENIED: &str = "Denied in Markhor";
pub const SKIPPED: &str = "Skipped in Markhor";
pub const NO_QUESTIONS: &str = "Markhor can't answer questions yet";

const WRITE_TOOLS: [(&str, &str); 4] = [
    ("Edit", "file_path"),
    ("MultiEdit", "file_path"),
    ("Write", "file_path"),
    ("NotebookEdit", "notebook_path"),
];

pub enum Reaction {
    Ask(AdapterEvent),
    Reply(String),
}

#[derive(Default)]
pub struct Approvals {
    pending: HashMap<String, Value>,
    questions: HashMap<String, (Value, Vec<AgentQuestion>)>,
    guard: ReferenceGuard,
}

impl Approvals {
    pub fn new(guard: ReferenceGuard) -> Self {
        Self {
            guard,
            ..Self::default()
        }
    }

    pub fn is_pending(&self) -> bool {
        !self.pending.is_empty() || !self.questions.is_empty()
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
            return self.on_question(request_id, request.input);
        }

        if let Some(message) = self.reference_denial(&request.tool_name, &request.input) {
            tracing::debug!(tool = %request.tool_name, "denied a write into a reference folder");

            return Reaction::Reply(deny_line(&request_id, &message));
        }

        let summary = approval_summary(&request.tool_name, &request.input);

        self.pending.insert(request_id.clone(), request.input);

        Reaction::Ask(AdapterEvent::ApprovalRequested {
            native_id: request_id,
            tool_name: request.tool_name,
            summary,
        })
    }

    fn reference_denial(&self, tool_name: &str, input: &Value) -> Option<String> {
        let field = WRITE_TOOLS
            .iter()
            .find(|(name, _)| *name == tool_name)
            .map(|(_, field)| *field)?;

        let path = input.get(field).and_then(Value::as_str)?;

        self.guard.guarded_root(path).map(|root| denial(path, root))
    }

    fn on_question(&mut self, request_id: String, input: Value) -> Reaction {
        let Some(questions) = parse_questions(&input) else {
            return Reaction::Reply(deny_line(&request_id, NO_QUESTIONS));
        };

        self.questions
            .insert(request_id.clone(), (input, questions.clone()));

        Reaction::Ask(AdapterEvent::QuestionAsked {
            native_id: request_id,
            questions,
        })
    }

    pub fn answer(&mut self, answer: QuestionAnswer) -> Option<String> {
        let Some((input, questions)) = self.questions.remove(&answer.native_id) else {
            tracing::debug!(native_id = %answer.native_id, "ignored answer for unknown question");

            return None;
        };

        if answer.skipped {
            return Some(deny_line(&answer.native_id, SKIPPED));
        }

        let updated = answered_input(input, &questions, &answer.answers);

        Some(allow_line(&answer.native_id, updated))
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
        let questions = self.questions.drain().map(|(native_id, _)| native_id);

        self.pending
            .drain()
            .map(|(native_id, _)| native_id)
            .chain(questions)
            .map(|native_id| deny_line(&native_id, DENIED))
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
    fn unparseable_questions_are_refused_without_waiting() {
        let mut approvals = Approvals::default();

        let ask = approvals.on_request(request("can_use_tool", "AskUserQuestion"));
        let other = approvals.on_request(request("elicitation", ""));

        assert!(matches!(ask, Reaction::Reply(line) if line.contains(NO_QUESTIONS)));
        assert!(matches!(other, Reaction::Reply(line) if line.contains(r#""subtype":"error""#)));
        assert!(!approvals.is_pending());
    }
}
