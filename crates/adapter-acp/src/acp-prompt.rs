use std::collections::HashMap;

use markhor_contract::adapter::{AdapterEvent, ApprovalDecision};
use markhor_contract::agent_controls::PermissionMode;
use markhor_contract::run_end::RunNotice;
use serde_json::json;
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

use crate::acp_end::TurnEnd;
use crate::acp_io::Conn;
use crate::acp_prompt_permission::Pending;
use crate::acp_timeouts::Timeouts;
use crate::acp_update::UpdateState;

pub struct Channels {
    pub interrupt: watch::Receiver<bool>,
    pub shutdown: watch::Receiver<()>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
}

#[derive(Debug, PartialEq)]
pub enum PromptResult {
    End(TurnEnd),
    AgentGone,
    CancelTimedOut,
    AdapterShutdown,
    ConsumerGone,
}

pub struct Prompt<'a> {
    pub conn: &'a mut Conn,
    pub events: &'a mpsc::Sender<AdapterEvent>,
    pub channels: &'a mut Channels,
    pub session_id: &'a str,
    pub label: &'a str,
    pub mode: PermissionMode,
    pub timeouts: Timeouts,
    pub(crate) prompt_id: u64,
    pub(crate) pending: HashMap<String, Pending>,
    pub(crate) cancel_by: Option<Instant>,
    pub(crate) permission_count: u64,
    pub(crate) last_heard: Instant,
    pub(crate) stalled: bool,
    pub(crate) updates: UpdateState,
    pub(crate) ignored: HashMap<String, u32>,
    /* enforced mode; none under full access */
    pub(crate) enforced_mode: Option<String>,
    interrupt_open: bool,
}

impl<'a> Prompt<'a> {
    pub fn new(
        conn: &'a mut Conn,
        events: &'a mpsc::Sender<AdapterEvent>,
        channels: &'a mut Channels,
        session: (&'a str, &'a str),
        mode: PermissionMode,
        timeouts: Timeouts,
    ) -> Self {
        Self {
            conn,
            events,
            channels,
            session_id: session.0,
            label: session.1,
            mode,
            timeouts,
            prompt_id: 0,
            pending: HashMap::new(),
            cancel_by: None,
            permission_count: 0,
            last_heard: Instant::now(),
            stalled: false,
            updates: UpdateState::default(),
            ignored: HashMap::new(),
            enforced_mode: None,
            interrupt_open: true,
        }
    }

    /* nothing cancelled, nothing awaiting a decision */
    pub fn idle(&self) -> bool {
        self.cancel_by.is_none() && self.pending.is_empty()
    }

    pub fn enforcing(mut self, mode: Option<String>) -> Self {
        self.enforced_mode = mode;

        self
    }

    pub async fn run(&mut self, prompt_id: u64) -> PromptResult {
        self.prompt_id = prompt_id;

        let result = self.drive().await;

        tracing::debug!(ignored = ?self.ignored, "acp updates not mapped");

        result
    }

    async fn drive(&mut self) -> PromptResult {
        loop {
            let deadline = self.next_deadline();

            let step = tokio::select! {
                changed = self.channels.interrupt.changed(), if self.interrupt_open => {
                    self.interrupt_open = changed.is_ok();
                    self.on_interrupt_signal().await
                }
                _ = self.channels.shutdown.changed() => Some(self.on_shutdown()),
                decision = self.channels.decisions.recv() => {
                    self.on_decision(decision).await
                }
                received = self.conn.recv() => self.on_received(received).await,
                () = sleep_until(deadline) => self.on_deadline().await,
            };

            if let Some(result) = step {
                return result;
            }
        }
    }

    fn next_deadline(&self) -> Instant {
        match (self.cancel_by, self.pending.is_empty(), self.stalled) {
            (Some(by), _, _) => by,
            (None, true, false) => self.last_heard + self.timeouts.silence,
            _ => Instant::now() + self.timeouts.silence,
        }
    }

    async fn on_interrupt_signal(&mut self) -> Option<PromptResult> {
        if !*self.channels.interrupt.borrow() || self.cancel_by.is_some() {
            return None;
        }

        self.cancel().await;

        None
    }

    pub(crate) async fn cancel(&mut self) {
        self.conn
            .notify("session/cancel", &json!({ "sessionId": self.session_id }));

        self.cancel_by = Some(Instant::now() + self.timeouts.cancel_grace);
        self.cancel_pending();
    }

    fn on_shutdown(&mut self) -> PromptResult {
        self.conn
            .notify("session/cancel", &json!({ "sessionId": self.session_id }));

        PromptResult::AdapterShutdown
    }

    async fn on_deadline(&mut self) -> Option<PromptResult> {
        if self.cancel_by.is_some() {
            return Some(PromptResult::CancelTimedOut);
        }

        if self.pending.is_empty() && !self.stalled {
            self.stalled = true;

            let minutes = self.timeouts.silence.as_secs() / 60;
            let text = format!("No activity from {} for {minutes} min.", self.label);

            return self
                .send(AdapterEvent::Notice(RunNotice::stalled(text)))
                .await;
        }

        None
    }
}
