use std::sync::atomic::Ordering;

use markhor_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer, SteerInput};
use markhor_contract::agent_input_limits::{InputOverload, MAX_QUEUED_LINES};
use markhor_contract::agent_input_select::Input;
use markhor_contract::ids::CommandId;
use serde_json::{Value, json};

use crate::drive::{Driver, Outcome};
use crate::rpc_error::RpcError;
use crate::steer_ledger::{NEXT_STEER_ID, SentSteer};
use crate::turn_input::text_input;
use crate::wire::{request_line, text_at};

/* what a turn/steer reply meant */
pub enum SteerReply {
    NotOurs,
    Taken,
    Refused(CommandId, String),
}

impl Driver {
    pub async fn on_input(
        &mut self,
        input: Input<Option<ApprovalDecision>, Option<QuestionAnswer>, Option<SteerInput>>,
    ) -> Option<Outcome> {
        match input {
            Input::Decision(Some(decision)) => return self.on_decision(decision).await,
            Input::Decision(None) => self.decisions_open = false,
            Input::Answer(Some(answer)) => self.on_answer(answer),
            Input::Answer(None) => self.answers_open = false,
            Input::Steer(steer) => return self.on_steer(steer).await,
        }

        None
    }

    pub async fn on_steer(&mut self, steer: Option<SteerInput>) -> Option<Outcome> {
        let Some(steer) = steer else {
            self.steers.open = false;

            return None;
        };

        /* the server sent these declines before the steer */
        while let Ok(decision) = self.decisions.try_recv() {
            if let Some(outcome) = self.on_decision(decision).await {
                return Some(outcome);
            }
        }

        while let Ok(answer) = self.answers.try_recv() {
            self.on_answer(answer);
        }

        if self.session.compacts() {
            tracing::info!(command_id = %steer.command_id, "codex cannot steer a compact turn");

            return self
                .refuse(
                    steer.command_id,
                    "Codex cannot take a steer during a compact.",
                )
                .await;
        }

        if self.steers.waiting.len() >= MAX_QUEUED_LINES {
            tracing::warn!(command_id = %steer.command_id, "steer refused; waiting list full");

            let reason = InputOverload::Lines {
                limit: MAX_QUEUED_LINES,
            };

            return self.refuse(steer.command_id, &reason.to_string()).await;
        }

        self.steers.waiting.push_back(steer);

        self.send_steers().await
    }

    pub async fn refuse(&self, command_id: CommandId, reason: &str) -> Option<Outcome> {
        let refused = AdapterEvent::SteerRefused {
            command_id,
            reason: reason.to_owned(),
        };

        (!self.emit(vec![refused]).await).then_some(Outcome::ConsumerGone)
    }

    pub fn turn_started(&self) -> bool {
        self.steers.started
    }

    pub async fn start_steering(&mut self) -> Option<Outcome> {
        self.steers.started = true;

        self.send_steers().await
    }

    /* full stdin refuses this steer and later ones */
    async fn refuse_waiting(
        &mut self,
        first: SteerInput,
        overload: InputOverload,
    ) -> Option<Outcome> {
        let reason = overload.to_string();
        let mut refused = vec![first];

        refused.extend(self.steers.waiting.drain(..));

        for steer in refused {
            tracing::warn!(command_id = %steer.command_id, %overload, "steer refused; stdin full");

            if let Some(outcome) = self.refuse(steer.command_id, &reason).await {
                return Some(outcome);
            }
        }

        None
    }

    /* only after turn/started names the active turn */
    async fn send_steers(&mut self) -> Option<Outcome> {
        if self.facts.interrupted {
            self.steers.waiting.clear();

            return None;
        }

        let (Some(thread), Some(turn)) = (self.session.thread_id(), self.session.turn_id()) else {
            return None;
        };

        if !self.steers.started {
            return None;
        }

        while let Some(steer) = self.steers.waiting.pop_front() {
            if let Err(overload) = self.stdin.room_for(steer.text.len()) {
                return self.refuse_waiting(steer, overload).await;
            }

            let request_id = NEXT_STEER_ID.fetch_add(1, Ordering::Relaxed);
            let params = json!({
                "threadId": thread,
                "expectedTurnId": turn,
                "clientUserMessageId": steer.command_id.to_string(),
                "input": [text_input(&steer.text)],
            });

            self.stdin
                .send(request_line(request_id, "turn/steer", params));
            self.steers.sent.push_back(SentSteer {
                request_id,
                command_id: steer.command_id,
                accepted: false,
            });
        }

        None
    }

    pub fn on_steer_reply(
        &mut self,
        id: Option<u64>,
        outcome: &Result<Value, RpcError>,
    ) -> SteerReply {
        let sent = &mut self.steers.sent;
        let Some(at) = id.and_then(|id| sent.iter().position(|steer| steer.request_id == id))
        else {
            return SteerReply::NotOurs;
        };

        match outcome {
            Ok(_) => sent[at].accepted = true,
            Err(error) => {
                if let Some(steer) = sent.remove(at) {
                    tracing::warn!(command_id = %steer.command_id, code = ?error.code, "codex refused a steer");

                    return SteerReply::Refused(
                        steer.command_id,
                        format!("Codex refused the steer: {error}"),
                    );
                }
            }
        }

        SteerReply::Taken
    }

    pub fn steer_events(&mut self, method: &str, params: &Value) -> Vec<AdapterEvent> {
        let from = text_at(params, "/threadId");

        if self
            .session
            .thread_id()
            .is_some_and(|ours| !from.is_empty() && from != ours)
        {
            return Vec::new();
        }

        match method {
            "item/started" | "item/completed" => self.steers.taken(&params["item"]),
            "turn/completed" => self
                .steers
                .ended(text_at(params, "/turn/status") == "completed"),
            _ => Vec::new(),
        }
    }
}
