use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;
use tokio::time::Instant;

use crate::codex_steer::SteerReply;
use crate::drive::{Driver, Outcome, Stop};
use crate::mcp_list::MCP_LIST_ID;
use crate::rpc_error::RpcError;
use crate::session::Advance;
use crate::turn_fence::{Gate, gate};
use crate::wire::{Message, parse_message};

impl Driver {
    pub async fn on_line(&mut self, line: &str) -> Option<Outcome> {
        self.last_output = Instant::now();

        if self.turn_queued {
            self.facts.saw_turn_output = true;
        }

        match parse_message(line) {
            Ok(Some(Message::Response { id, outcome })) => self.on_response(id, outcome).await,
            Ok(Some(Message::Notification { method, params })) => {
                self.on_notification(&method, &params).await
            }
            Ok(Some(Message::ServerRequest { id, method, params })) => {
                self.on_server_request(&id, &method, &params).await
            }
            Ok(None) => {
                tracing::debug!("ignored non JSON-RPC codex line");

                None
            }
            Err(error) => {
                tracing::debug!(%error, "ignored unparsable codex stdout line");

                None
            }
        }
    }

    async fn on_response(
        &mut self,
        id: Option<u64>,
        outcome: Result<Value, RpcError>,
    ) -> Option<Outcome> {
        match self.on_steer_reply(id, &outcome) {
            SteerReply::NotOurs => {}
            SteerReply::Taken => return None,
            SteerReply::Refused(command_id, reason) => {
                return self.refuse(command_id, &reason).await;
            }
        }

        if self.on_interrupt_reply(id, &outcome) {
            return None;
        }

        if id == Some(MCP_LIST_ID) {
            return self.on_mcp_list(outcome).await;
        }

        let advance = self.session.response(id, outcome);

        if let Some(outcome) = self.advance(advance).await {
            return Some(outcome);
        }

        self.replay_held().await
    }

    pub async fn advance(&mut self, advance: Advance) -> Option<Outcome> {
        match advance {
            Advance::Ignore => None,
            Advance::OpenThread(lines) => {
                if !self.facts.interrupted {
                    lines.into_iter().for_each(|line| self.stdin.send(line));
                }

                None
            }
            Advance::StartTurn { started, line } => {
                if !self.emit(started).await {
                    return Some(Outcome::ConsumerGone);
                }

                self.start_turn(line);

                None
            }
            Advance::TurnAccepted => self.native_turn().await,
            Advance::Reject(end) => Some(Outcome::Stopped(Stop::Reject(end))),
            Advance::ResumeLost => Some(Outcome::Stopped(Stop::Lost)),
        }
    }

    /* kept so later cuts can name this turn */
    async fn native_turn(&mut self) -> Option<Outcome> {
        let turn = self.session.turn_id().map(str::to_owned);
        let turn_ref = turn.filter(|_| !self.session.compacts())?;

        if self.emit(vec![AdapterEvent::NativeTurn { turn_ref }]).await {
            return None;
        }

        Some(Outcome::ConsumerGone)
    }

    fn start_turn(&mut self, line: String) {
        let Some(ack) = self.turn_ack.take() else {
            return;
        };

        if self.facts.interrupted {
            return;
        }

        self.turn_queued = true;
        self.stdin.send_tracked(line, ack);
        self.ask_mcp_list();
    }

    async fn on_notification(&mut self, method: &str, params: &Value) -> Option<Outcome> {
        if method == "serverRequest/resolved" {
            self.on_request_resolved(params);
        }

        match gate(
            self.session.thread_id(),
            self.session.turn_id(),
            method,
            params,
        ) {
            Gate::Pass => {}
            Gate::Hold => {
                self.held.push((method.to_owned(), params.clone()));

                return None;
            }
            Gate::Drop => {
                tracing::debug!(method, "dropped an earlier turn's codex notification");

                return None;
            }
        }

        if let Some(outcome) = self.normalized(method, params).await {
            return Some(outcome);
        }

        self.replay_held().await
    }

    /* held ones run once our id is known */
    async fn replay_held(&mut self) -> Option<Outcome> {
        self.session.turn_id()?;

        for (method, params) in std::mem::take(&mut self.held) {
            let thread = self.session.thread_id();
            let ours = gate(thread, self.session.turn_id(), &method, &params) == Gate::Pass;

            if !ours {
                continue;
            }

            if let Some(outcome) = self.normalized(&method, &params).await {
                return Some(outcome);
            }
        }

        None
    }

    async fn normalized(&mut self, method: &str, params: &Value) -> Option<Outcome> {
        let mut steered = self.steer_events(method, params);
        let normalized = self.normalizer.notification(
            method,
            params,
            self.session.thread_id(),
            self.facts.interrupted,
        );

        if let Some(turn) = normalized.turn {
            self.session.note_turn(&turn);
            let gone = self.start_steering().await;

            self.send_interrupt();

            if gone.is_some() {
                return gone;
            }
        }

        steered.extend(normalized.events);

        if !self.emit(steered).await {
            return Some(Outcome::ConsumerGone);
        }

        normalized.end.map(|end| Outcome::Stopped(Stop::Turn(end)))
    }

    pub async fn emit(&self, events: Vec<AdapterEvent>) -> bool {
        for event in events {
            if self.events.send(event).await.is_err() {
                return false;
            }
        }

        true
    }
}
