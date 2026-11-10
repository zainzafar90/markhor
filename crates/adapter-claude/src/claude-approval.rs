use std::collections::HashMap;

use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision, QuestionAnswer};
use markhor_contract::question::AgentQuestion;
use serde_json::Value;

use crate::control::{ControlRequest, allow_line, allow_session_line, deny_line, error_line};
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
    pending: HashMap<String, (Value, Vec<Value>)>,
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

        let can_allow_session = !request.permission_suggestions.is_empty();

        self.pending.insert(
            request_id.clone(),
            (request.input, request.permission_suggestions),
        );

        Reaction::Ask(AdapterEvent::ApprovalRequested {
            native_id: request_id,
            tool_name: request.tool_name,
            summary,
            can_allow_session,
            origin: None,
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

    /* true: the agent offered a grant to remember */
    pub fn can_remember(&self, native_id: &str) -> bool {
        self.pending
            .get(native_id)
            .is_some_and(|(_, suggestions)| !suggestions.is_empty())
    }

    pub fn decide(&mut self, decision: ApprovalDecision) -> Option<String> {
        let Some((input, suggestions)) = self.pending.remove(&decision.native_id) else {
            tracing::debug!(native_id = %decision.native_id, "ignored decision for unknown approval");

            return None;
        };

        match decision.answer {
            ApprovalAnswer::Deny => Some(deny_line(&decision.native_id, DENIED)),
            ApprovalAnswer::AllowSession if !suggestions.is_empty() => {
                Some(allow_session_line(&decision.native_id, input, &suggestions))
            }
            ApprovalAnswer::Allow | ApprovalAnswer::AllowSession => {
                Some(allow_line(&decision.native_id, input))
            }
        }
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
#[path = "approval-tests.rs"]
mod tests;
