use serde_json::Value;
use tokio::time::Instant;
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision};

use crate::approval::{DENIED_OUTPUT, QUESTION_OUTPUT, Request, classify, reply_for};
use crate::approval_summary::summary;
use crate::drive::{Driver, Outcome};
use crate::items::ToolItem;
use crate::wire::native_id;

pub struct Pending {
    rpc_id: Value,
    tool: ToolItem,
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
        let Some(pending) = self.pending.remove(&decision.native_id) else {
            tracing::debug!(
                native_id = %decision.native_id,
                "ignored decision for an unknown codex approval"
            );

            return None;
        };

        self.last_output = Instant::now();

        let events = self.answer(pending, decision.allow);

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
            self.stdin
                .send(reply_for(&pending.rpc_id, &pending.tool, false));
        }
    }

    fn ask(&mut self, id: &Value, tool: ToolItem) -> Vec<AdapterEvent> {
        if self.facts.interrupted {
            self.stdin.send(reply_for(id, &tool, false));

            return Vec::new();
        }

        let native_id = native_id(id);
        let requested = AdapterEvent::ApprovalRequested {
            native_id: native_id.clone(),
            tool_name: tool.name.clone(),
            summary: summary(&tool, self.normalizer.file_changes(&tool.id)),
        };

        let pending = Pending {
            rpc_id: id.clone(),
            tool,
        };

        self.pending.insert(native_id, pending);

        vec![requested]
    }

    /* reported here; codex's declined item is then suppressed */
    fn answer(&mut self, pending: Pending, allow: bool) -> Vec<AdapterEvent> {
        self.stdin
            .send(reply_for(&pending.rpc_id, &pending.tool, allow));

        if allow {
            return Vec::new();
        }

        self.normalizer.declined(&pending.tool, DENIED_OUTPUT)
    }
}
