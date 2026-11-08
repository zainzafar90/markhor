use std::collections::VecDeque;
use std::sync::atomic::AtomicU64;

use markhor_contract::adapter::{AdapterEvent, SteerInput};
use markhor_contract::ids::CommandId;
use serde_json::Value;
use tokio::sync::mpsc;

use crate::wire::text_at;

/* above every fixed id; unique per process */
pub static NEXT_STEER_ID: AtomicU64 = AtomicU64::new(1_000);

pub struct SentSteer {
    pub request_id: u64,
    pub command_id: CommandId,
    pub accepted: bool,
}

/* one turn's steers, FIFO; forgotten at its end */
pub struct Steers {
    pub inbox: mpsc::Receiver<SteerInput>,
    pub open: bool,
    pub started: bool,
    pub waiting: VecDeque<SteerInput>,
    pub sent: VecDeque<SentSteer>,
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
    pub fn taken(&mut self, item: &Value) -> Vec<AdapterEvent> {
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
    pub fn ended(&mut self, completed: bool) -> Vec<AdapterEvent> {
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
