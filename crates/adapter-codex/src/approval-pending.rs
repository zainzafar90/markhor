use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision};
use markhor_contract::session_grant::announce_session_grant;
use serde_json::Value;
use tokio::sync::oneshot;
use tokio::time::Instant;

use crate::approval::{
    DENIED_OUTPUT, QUESTION_OUTPUT, Request, can_allow_session, classify, reply_for,
};
use crate::approval_reference::reference_denial;
use crate::approval_summary::summary;
use crate::drive::{Driver, Outcome};
use crate::items::ToolItem;
use crate::question::skip_line;
use crate::wire::native_id;

pub enum Waiting {
    Approval(ToolItem),
    Question,
}

pub struct Pending {
    pub rpc_id: Value,
    pub waiting: Waiting,
}

impl Pending {
    fn refusal(&self) -> String {
        match &self.waiting {
            Waiting::Approval(tool) => reply_for(&self.rpc_id, tool, ApprovalAnswer::Deny),
            Waiting::Question => skip_line(&self.rpc_id),
        }
    }
}

impl Driver {
    pub async fn on_server_request(
        &mut self,
        id: &Value,
        method: &str,
        params: &Value,
    ) -> Option<Outcome> {
        let events = match classify(id, method, params) {
            Request::Approval(tool) => self.ask(id, tool),
            Request::Ask(questions) => self.ask_questions(id, questions),
            Request::Question { reply, tool } => {
                self.stdin.send(reply);
                self.normalizer.declined(&tool, QUESTION_OUTPUT)
            }
            Request::Refuse(reply) => {
                self.stdin.send(reply);

                return None;
            }
        };

        (!self.emit(events).await).then_some(Outcome::ConsumerGone)
    }

    pub async fn on_decision(&mut self, decision: ApprovalDecision) -> Option<Outcome> {
        let Some((rpc_id, tool)) = self.take_approval(&decision.native_id) else {
            tracing::debug!(
                native_id = %decision.native_id,
                "ignored decision for an unknown codex approval"
            );

            return None;
        };

        self.last_output = Instant::now();

        let events = self.answer(&rpc_id, &tool, &decision);

        (!self.emit(events).await).then_some(Outcome::ConsumerGone)
    }

    pub fn on_request_resolved(&mut self, params: &Value) {
        if let Some(id) = params.get("requestId") {
            self.pending.remove(&native_id(id));
        }
    }

    /* codex needs each reply before turn/interrupt */
    pub fn decline_pending(&mut self) {
        for pending in std::mem::take(&mut self.pending).into_values() {
            self.stdin.send(pending.refusal());
        }
    }

    fn ask(&mut self, id: &Value, tool: ToolItem) -> Vec<AdapterEvent> {
        if self.facts.interrupted {
            self.stdin.send(reply_for(id, &tool, ApprovalAnswer::Deny));

            return Vec::new();
        }

        let started = self.normalizer.file_changes(&tool.id);

        if let Some(message) = reference_denial(&self.guard, &tool, started) {
            tracing::debug!(tool = %tool.name, "declined a write into a reference folder");
            self.stdin.send(reply_for(id, &tool, ApprovalAnswer::Deny));

            return self.normalizer.declined(&tool, &message);
        }

        let native_id = native_id(id);
        let requested = AdapterEvent::ApprovalRequested {
            native_id: native_id.clone(),
            tool_name: tool.name.clone(),
            summary: summary(&tool, self.normalizer.file_changes(&tool.id)),
            can_allow_session: can_allow_session(&tool),
        };

        let pending = Pending {
            rpc_id: id.clone(),
            waiting: Waiting::Approval(tool),
        };

        self.pending.insert(native_id, pending);

        vec![requested]
    }

    /* reported here; codex's declined item is then suppressed */
    fn answer(
        &mut self,
        rpc_id: &Value,
        tool: &ToolItem,
        decision: &ApprovalDecision,
    ) -> Vec<AdapterEvent> {
        let answer = decision.answer;
        let line = reply_for(rpc_id, tool, answer);

        if answer == ApprovalAnswer::AllowSession && can_allow_session(tool) {
            let (done, written) = oneshot::channel();

            self.stdin.send_tracked(line, done);
            announce_session_grant(written, self.events.clone(), decision.native_id.clone());
        } else {
            self.stdin.send(line);
        }

        if answer.allows() {
            return Vec::new();
        }

        self.normalizer.declined(tool, DENIED_OUTPUT)
    }

    fn take_approval(&mut self, native_id: &str) -> Option<(Value, ToolItem)> {
        match self.pending.remove(native_id)? {
            Pending {
                rpc_id,
                waiting: Waiting::Approval(tool),
            } => Some((rpc_id, tool)),
            question => {
                self.pending.insert(native_id.to_owned(), question);

                None
            }
        }
    }
}
