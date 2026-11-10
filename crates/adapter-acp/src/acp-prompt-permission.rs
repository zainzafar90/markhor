use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision};
use markhor_contract::run_end::RunNotice;
use serde_json::Value;

use crate::acp_call::refuse_request;
use crate::acp_permission::{
    Ask, allow_option, always_option, auto_answer, cancelled, reject_option, selected,
};
use crate::acp_prompt::{Prompt, PromptResult};
use crate::acp_wire::INVALID_PARAMS;

fn refused_notice() -> AdapterEvent {
    AdapterEvent::Notice(RunNotice::approval_refused(
        "The agent offered no way to allow this, so it was cancelled instead.",
    ))
}

#[derive(Debug)]
pub struct Pending {
    pub rpc_id: Value,
    pub ask: Ask,
}

impl Prompt<'_> {
    pub(crate) async fn on_request(
        &mut self,
        id: Value,
        method: &str,
        params: &Value,
    ) -> Option<PromptResult> {
        if method != "session/request_permission" {
            refuse_request(self.conn, &id, method);

            return None;
        }

        let ask = crate::acp_permission::parse_ask(params);

        if ask.session_id != self.session_id {
            tracing::warn!("permission request for another session refused");
            self.conn
                .reply_error(&id, INVALID_PARAMS, "unknown session");

            return None;
        }

        if self.cancel_by.is_some() {
            self.conn.reply(&id, &cancelled());

            return None;
        }

        if let Some(option) = auto_answer(self.mode, &ask) {
            self.conn.reply(&id, &selected(option));

            return None;
        }

        self.permission_count += 1;

        let native_id = format!("perm-{}", self.permission_count);
        let event = AdapterEvent::ApprovalRequested {
            native_id: native_id.clone(),
            tool_name: ask.tool_name.clone(),
            summary: ask.summary.clone(),
            can_allow_session: always_option(&ask.options).is_some(),
            origin: None,
        };

        self.pending.insert(native_id, Pending { rpc_id: id, ask });

        self.send(event).await
    }

    pub(crate) async fn on_decision(
        &mut self,
        decision: Option<ApprovalDecision>,
    ) -> Option<PromptResult> {
        let Some(decision) = decision else {
            return Some(PromptResult::ConsumerGone);
        };
        let Some(pending) = self.pending.remove(&decision.native_id) else {
            tracing::debug!("decision for a permission nobody waits on");

            return None;
        };
        let options = &pending.ask.options;
        let chosen = match decision.answer {
            ApprovalAnswer::Allow => allow_option(options),
            ApprovalAnswer::AllowSession => {
                always_option(options).or_else(|| allow_option(options))
            }
            ApprovalAnswer::Deny => reject_option(options),
        };
        let refused = chosen.is_none() && decision.answer != ApprovalAnswer::Deny;
        let outcome = chosen.map_or_else(cancelled, selected);

        self.conn.reply(&pending.rpc_id, &outcome);

        match refused {
            true => self.send(refused_notice()).await,
            false => None,
        }
    }

    /* a stop cancels every open request */
    pub(crate) fn cancel_pending(&mut self) {
        for (_, pending) in self.pending.drain() {
            self.conn.reply(&pending.rpc_id, &cancelled());
        }
    }
}
