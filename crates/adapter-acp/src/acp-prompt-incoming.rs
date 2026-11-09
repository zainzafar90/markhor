use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;
use tokio::time::Instant;

use crate::acp_call::CallError;
use crate::acp_config_update::config_current;
use crate::acp_end::{TurnEnd, end_for_stop};
use crate::acp_io::Recv;
use crate::acp_prompt::{Prompt, PromptResult};
use crate::acp_session::describe;
use crate::acp_update::{Mapped, map_update};
use crate::acp_wire::{Incoming, RpcError};

fn switched_model(update: &Value) -> Option<&str> {
    match update.get("sessionUpdate").and_then(Value::as_str) {
        Some("config_option_update") => config_current(update, "model"),
        _ => None,
    }
}

impl Prompt<'_> {
    pub(crate) async fn on_received(&mut self, received: Recv) -> Option<PromptResult> {
        self.last_heard = Instant::now();
        self.stalled = false;

        match received {
            Recv::Closed(reason) => {
                tracing::debug!(?reason, "agent output closed mid-turn");

                Some(PromptResult::AgentGone)
            }
            Recv::Msg(Incoming::Notification { method, params }) => {
                self.on_notification(&method, &params).await
            }
            Recv::Msg(Incoming::Request { id, method, params }) => {
                self.on_request(id, &method, &params).await
            }
            Recv::Msg(Incoming::Response { id, result }) if id == self.prompt_id => {
                Some(self.on_prompt_answer(result))
            }
            Recv::Msg(Incoming::Response { id, .. }) => {
                tracing::debug!(id, "response to a call nobody waits for");

                None
            }
        }
    }

    fn on_prompt_answer(&self, result: Result<Value, RpcError>) -> PromptResult {
        let end = match result {
            Ok(answer) => {
                let stop = answer
                    .get("stopReason")
                    .and_then(Value::as_str)
                    .unwrap_or("");

                end_for_stop(stop)
            }
            Err(rpc) => {
                let error = CallError::Rpc(rpc);

                match error.is_auth_required() {
                    true => TurnEnd::signed_out(format!("Sign in to {}.", self.label)),
                    false => TurnEnd::failed(describe("session/prompt", &error)),
                }
            }
        };

        PromptResult::End(end)
    }

    async fn on_notification(&mut self, method: &str, params: &Value) -> Option<PromptResult> {
        if method != "session/update" {
            *self.ignored.entry(method.to_owned()).or_default() += 1;

            return None;
        }

        if params.get("sessionId").and_then(Value::as_str) != Some(self.session_id) {
            tracing::warn!("update for another session ignored");
            *self
                .ignored
                .entry("session/update:other-session".to_owned())
                .or_default() += 1;

            return None;
        }

        let update = params.get("update").unwrap_or(&Value::Null);

        if let Some(end) = self.drift(update) {
            return Some(PromptResult::End(end));
        }

        if let Some(model) = switched_model(update) {
            self.conn.watch.note_model(model);

            return self
                .send(AdapterEvent::ModelChanged(model.to_owned()))
                .await;
        }

        match map_update(update, &mut self.updates) {
            Mapped::Events(events) => {
                for event in events {
                    if let Some(result) = self.send(event).await {
                        return Some(result);
                    }
                }
            }
            Mapped::Ignored(kind) => *self.ignored.entry(kind).or_default() += 1,
            Mapped::Exhausted => {
                return Some(PromptResult::End(TurnEnd::unknown(
                    "The agent exceeded the tool tracking budget; its work may have run.",
                )));
            }
        }

        None
    }

    /* verified mode drift must stop the agent */
    fn drift(&self, update: &Value) -> Option<TurnEnd> {
        let wanted = self.enforced_mode.as_deref()?;
        let kind = update.get("sessionUpdate").and_then(Value::as_str);
        let now = update.get("currentModeId").and_then(Value::as_str);

        match (kind, now) {
            (Some("current_mode_update"), Some(now)) if now != wanted => {
                Some(TurnEnd::unknown(format!(
                    "{} switched itself to mode {now}, outside the permission setting; the turn was stopped and its work may have run.",
                    self.label
                )))
            }
            _ => None,
        }
    }

    pub(crate) async fn send(&self, event: AdapterEvent) -> Option<PromptResult> {
        match self.events.send(event).await {
            Ok(()) => None,
            Err(_) => Some(PromptResult::ConsumerGone),
        }
    }
}
