use markhor_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer};
use markhor_contract::agent_input_select::{Input, next_input};
use markhor_contract::agent_stdout_lines::AgentLines;
use markhor_contract::session_grant::GrantNotices;
use tokio::process::{Child, ChildStdout};
use tokio::sync::{mpsc, watch};
use tokio::time::{Instant, sleep_until};

use crate::adapter::Timeouts;
use crate::agent_process::Carry;
use crate::approval::Approvals;
use crate::ending::TurnFacts;
use crate::escalation::Escalation;
use crate::group::ProcessGroup;
use crate::normalize::{Normalizer, Stop};
use crate::stdin::StdinLink;

#[path = "drive/drive-background.rs"]
mod background;
#[path = "drive/drive-fence.rs"]
mod fence;
#[path = "drive/drive-line.rs"]
mod line;
#[path = "drive/claude-signals.rs"]
mod signals;
#[path = "drive/drive-watchdog.rs"]
mod watchdog;

pub use fence::{Fence, is_plan_tool};

pub enum Outcome {
    WakeSettled,
    ModeDrift,
    Stopped(Stop),
    NoResult(Option<String>),
    AdapterGone,
    ConsumerGone,
}

pub struct Driver {
    pub facts: TurnFacts,
    pub stdin: StdinLink,
    pub written_known: bool,
    pub normalizer: Normalizer,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub decisions: mpsc::Receiver<ApprovalDecision>,
    pub answers: mpsc::Receiver<QuestionAnswer>,
    pub shutdown: watch::Receiver<()>,
    pub timeouts: Timeouts,
    pub interrupt_id: String,
    pub started: Instant,
    /* warm turns may never send init */
    pub warm: bool,
    pub waiting_wake: bool,
    pub carry: Carry,
    pub fence: Fence,
    /* set_model and effort requests in flight */
    pub settings_requests: Vec<String>,
    /* the live mode may now differ from launch */
    pub plan_switched: bool,
    pub steering: crate::steer_ledger::SteerLedger,
    pub stops: crate::steer_inbox::StopInbox,
    last_output: Instant,
    /* top-level tool_use ids awaiting results */
    open_tools: std::collections::HashSet<String>,
    agent_calls: background::AgentCalls,
    interrupt_open: bool,
    decisions_open: bool,
    answers_open: bool,
    approvals: Approvals,
    escalation: Option<Escalation>,
    exited: bool,
    pub grants: GrantNotices,
}

impl Driver {
    pub fn new(
        stdin: StdinLink,
        normalizer: Normalizer,
        events: mpsc::Sender<AdapterEvent>,
        channels: (
            watch::Receiver<bool>,
            mpsc::Receiver<ApprovalDecision>,
            mpsc::Receiver<QuestionAnswer>,
            watch::Receiver<()>,
        ),
        timeouts: Timeouts,
        interrupt_id: String,
        approvals: Approvals,
    ) -> Self {
        let now = Instant::now();

        Self {
            facts: TurnFacts::default(),
            stdin,
            written_known: false,
            normalizer,
            events,
            interrupt: channels.0,
            decisions: channels.1,
            answers: channels.2,
            shutdown: channels.3,
            timeouts,
            interrupt_id,
            started: now,
            warm: false,
            waiting_wake: false,
            carry: Carry::default(),
            fence: Fence::Open,
            settings_requests: Vec::new(),
            plan_switched: false,
            steering: Default::default(),
            stops: Default::default(),
            last_output: now,
            open_tools: Default::default(),
            agent_calls: Default::default(),
            interrupt_open: true,
            decisions_open: true,
            answers_open: true,
            approvals,
            escalation: None,
            exited: false,
            grants: GrantNotices::default(),
        }
    }

    pub async fn drive(
        &mut self,
        lines: &mut AgentLines<ChildStdout>,
        child: &mut Child,
        group: &ProcessGroup,
    ) -> Outcome {
        loop {
            let watchdog = self.watchdog_deadline();
            let escalation = self.escalation_deadline();

            tokio::select! {
                line = lines.next_line() => match line {
                    Ok(Some(line)) => {
                        if let Some(outcome) = self.on_line(&line).await {
                            return outcome;
                        }
                    }
                    Ok(None) => return self.held_or(Outcome::NoResult(None)).await,
                    Err(error) => {
                        tracing::warn!(%error, "claude stdout read failed");

                        return Outcome::NoResult(None);
                    }
                },
                written = &mut self.stdin.written, if !self.written_known && !self.waiting_wake => {
                    self.facts.prompt_written = written.unwrap_or(false);
                    self.written_known = true;
                }
                changed = self.interrupt.changed(), if self.interrupt_open && !self.facts.interrupted => {
                    self.on_interrupt_signal(changed.is_ok());
                }
                input = next_input(
                    self.timeouts.select,
                    self.decisions_open.then(|| self.decisions.recv()),
                    self.answers_open.then(|| self.answers.recv()),
                    (!self.waiting_wake && self.steering.inbox.listening())
                        .then(|| self.steering.inbox.next()),
                ) => match input {
                    Input::Decision(decision) => self.on_decision(decision),
                    Input::Answer(answer) => self.on_answer(answer),
                    Input::Steer(steer) => {
                        if let Some(outcome) = self.on_steer(steer).await {
                            return outcome;
                        }
                    }
                },
                task = self.stops.next() => self.on_stop_task(task),
                _ = Escalation::ready(escalation, group), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(watchdog), if self.watchdog_armed() => {
                    return self.held_or(Outcome::NoResult(Some(self.watchdog_reason()))).await;
                }
                status = child.wait(), if !self.exited => {
                    tracing::debug!(?status, "claude leader exited");
                    self.exited = true;
                    group.kill();
                }
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }
}
