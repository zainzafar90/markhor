use std::collections::VecDeque;
use std::sync::atomic::{AtomicU64, Ordering};

use markhor_contract::adapter::{AdapterEvent, SteerInput};
use markhor_contract::ids::CommandId;
use serde_json::{Value, json};
use tokio::sync::mpsc;

use crate::drive::{Driver, Outcome};
use crate::rpc_error::RpcError;
use crate::turn_input::text_input;
use crate::wire::{request_line, text_at};

/* above every fixed id; unique per process */
static NEXT_STEER_ID: AtomicU64 = AtomicU64::new(1_000);

struct SentSteer {
    request_id: u64,
    command_id: CommandId,
    accepted: bool,
}

/* one turn's steers, FIFO; forgotten at its end */
pub struct Steers {
    pub inbox: mpsc::Receiver<SteerInput>,
    pub open: bool,
    started: bool,
    waiting: VecDeque<SteerInput>,
    sent: VecDeque<SentSteer>,
}

fn delivered(steer: SentSteer) -> AdapterEvent {
    AdapterEvent::SteerDelivered {
        command_id: steer.command_id,
    }
}

impl Steers {
    pub fn new(inbox: mpsc::Receiver<SteerInput>) -> Self {
        Self {
            inbox,
            open: true,
            started: false,
            waiting: VecDeque::new(),
            sent: VecDeque::new(),
        }
    }

    /* its userMessage item delivers every earlier one */
    fn taken(&mut self, item: &Value) -> Vec<AdapterEvent> {
        let client = text_at(item, "/clientId");

        if text_at(item, "/type") != "userMessage" || client.is_empty() {
            return Vec::new();
        }

        let Some(at) = self
            .sent
            .iter()
            .position(|steer| steer.command_id.to_string() == client)
        else {
            return Vec::new();
        };

        self.sent.drain(..=at).map(delivered).collect()
    }

    /* accepted ones were the completed turn's input */
    fn ended(&mut self, completed: bool) -> Vec<AdapterEvent> {
        self.waiting.clear();

        let (taken, lost): (Vec<_>, Vec<_>) = self
            .sent
            .drain(..)
            .partition(|steer| completed && steer.accepted);

        for steer in lost {
            tracing::info!(command_id = %steer.command_id, "codex turn ended before a steer");
        }

        taken.into_iter().map(delivered).collect()
    }
}

impl Driver {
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

            return None;
        }

        self.steers.waiting.push_back(steer);
        self.send_steers();

        None
    }

    pub fn turn_started(&self) -> bool {
        self.steers.started
    }

    pub fn start_steering(&mut self) {
        self.steers.started = true;
        self.send_steers();
    }

    /* only after turn/started names the active turn */
    fn send_steers(&mut self) {
        if self.facts.interrupted {
            self.steers.waiting.clear();

            return;
        }

        let (Some(thread), Some(turn)) = (self.session.thread_id(), self.session.turn_id()) else {
            return;
        };

        if !self.steers.started {
            return;
        }

        while let Some(steer) = self.steers.waiting.pop_front() {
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
    }

    /* true when the reply was a steer's */
    pub fn on_steer_reply(&mut self, id: Option<u64>, outcome: &Result<Value, RpcError>) -> bool {
        let sent = &mut self.steers.sent;
        let Some(at) = id.and_then(|id| sent.iter().position(|steer| steer.request_id == id))
        else {
            return false;
        };

        match outcome {
            Ok(_) => sent[at].accepted = true,
            Err(error) => {
                if let Some(steer) = sent.remove(at) {
                    tracing::warn!(command_id = %steer.command_id, %error, "codex refused a steer");
                }
            }
        }

        true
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
