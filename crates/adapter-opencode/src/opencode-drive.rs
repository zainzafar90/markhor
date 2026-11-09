use std::collections::{HashMap, HashSet};

use markhor_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer};
use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until};

use crate::adapter::Timeouts;
use crate::approval_drive::{Unsettled, next_from};
use crate::ask_replies::Replies;
use crate::bus::Native;
use crate::ending::TurnFacts;
use crate::form::PendingForm;
use crate::http::{HttpError, Reply};
use crate::interrupt::{Stopped, became_true};
use crate::mcp_status::{McpRefresh, is_mcp_change};
use crate::normalize::Normalizer;
use crate::recover::poll_prompt;
use crate::server::Live;
use crate::session_api::SessionApi;
use crate::shell_live::ShellPolls;
use crate::sse::EventStream;
use crate::steer_inbox::Steering;
use crate::wire::parse_frame;

pub type PromptTask = JoinHandle<Result<Reply, HttpError>>;

pub type Channels = (
    watch::Receiver<bool>,
    watch::Receiver<()>,
    mpsc::Receiver<ApprovalDecision>,
    mpsc::Receiver<QuestionAnswer>,
);

pub enum Outcome {
    Native(Native),
    Rejected(String),
    NoResult(Option<String>),
    InterruptTimedOut,
    AdapterGone,
    ConsumerGone,
}

pub struct Driver {
    pub api: SessionApi,
    pub live: Live,
    pub normalizer: Normalizer,
    pub facts: TurnFacts,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub shutdown: watch::Receiver<()>,
    pub(crate) decisions: Option<mpsc::Receiver<ApprovalDecision>>,
    /* permission id to its session */
    pub(crate) pending: HashMap<String, String>,
    pub(crate) answers: Option<mpsc::Receiver<QuestionAnswer>>,
    pub(crate) forms: HashMap<String, PendingForm>,
    /* answers OpenCode may not have received */
    pub(crate) unsettled: HashMap<String, Unsettled>,
    pub(crate) replies: Replies,
    pub(crate) mcp: McpRefresh,
    pub(crate) shells: ShellPolls,
    pub timeouts: Timeouts,
    pub prompt: Option<PromptTask>,
    pub(crate) steering: Steering,
    pub anchor: Option<String>,
    pub(crate) fresh: Option<crate::fresh_start::FreshStart>,
    pub(crate) prompt_id: Option<String>,
    pub(crate) command: bool,
    pub(crate) command_ref_due: bool,
    pub(crate) command_before: Option<HashSet<String>>,
    pub reconcile_pending: bool,
    pub(crate) interrupt_open: bool,
    pub(crate) interrupt_sent: bool,
    pub(crate) interrupt_task: Option<JoinHandle<Result<Stopped, String>>>,
    pub(crate) interrupt_deadline: Option<Instant>,
    pub(crate) last_activity: Instant,
    pub(crate) quiet_checked: Instant,
}

impl Driver {
    pub fn new(
        api: SessionApi,
        live: Live,
        events: mpsc::Sender<AdapterEvent>,
        channels: Channels,
        timeouts: Timeouts,
        prompt: PromptTask,
        steering: Steering,
    ) -> Self {
        let (mut interrupt, shutdown, decisions, answers) = channels;

        /* an interrupt may predate the loop */
        interrupt.mark_changed();

        Self {
            normalizer: Normalizer::new(&api.session),
            api,
            live,
            facts: TurnFacts::default(),
            events,
            interrupt,
            shutdown,
            decisions: Some(decisions),
            pending: HashMap::new(),
            answers: Some(answers),
            forms: HashMap::new(),
            unsettled: HashMap::new(),
            replies: Replies::default(),
            mcp: McpRefresh::default(),
            shells: ShellPolls::default(),
            timeouts,
            prompt: Some(prompt),
            steering,
            anchor: None,
            fresh: None,
            prompt_id: None,
            command: false,
            command_ref_due: false,
            command_before: None,
            reconcile_pending: false,
            interrupt_open: true,
            interrupt_sent: false,
            interrupt_task: None,
            interrupt_deadline: None,
            last_activity: Instant::now(),
            quiet_checked: Instant::now(),
        }
    }

    pub async fn drive(&mut self, mut stream: EventStream) -> Outcome {
        loop {
            let watchdog = self.last_activity + self.timeouts.silence;
            let grace = self.interrupt_deadline.unwrap_or(watchdog);
            let quiet = self.quiet_deadline(&stream);

            tokio::select! {
                next = stream.next() => {
                    let step = match next {
                        Ok(Some(event)) if is_mcp_change(&event) => {
                            self.trigger_mcp();

                            continue;
                        }
                        Ok(Some(event)) => match parse_frame(&event) {
                            Some(frame) => self.normalizer.frame(frame),
                            None => continue,
                        },
                        Ok(None) | Err(_) => {
                            if let Some(outcome) = self.reopen(&mut stream).await {
                                return outcome;
                            }

                            continue;
                        }
                    };

                    if let Some(outcome) = self.apply(step).await {
                        return outcome;
                    }
                }
                joined = poll_prompt(&mut self.prompt), if self.prompt.is_some() => {
                    self.prompt = None;

                    if let Some(outcome) = self.on_prompt(joined).await {
                        return outcome;
                    }
                }
                wake = self.steering.wake() => {
                    if let Some(outcome) = self.on_steer_wake(wake).await {
                        return outcome;
                    }
                }
                decision = next_from(&mut self.decisions), if self.decisions.is_some() => {
                    self.on_decision(decision).await;
                }
                answer = next_from(&mut self.answers), if self.answers.is_some() => {
                    self.on_answer(answer).await;
                }
                Some(done) = self.replies.tasks.join_next(), if !self.replies.tasks.is_empty() => {
                    self.on_replied(done).await;
                }
                Some(done) = self.mcp.tasks.join_next(), if !self.mcp.tasks.is_empty() => {
                    if !self.on_mcp_done(done).await {
                        return Outcome::ConsumerGone;
                    }
                }
                changed = self.interrupt.changed(), if self.interrupt_open && !self.facts.interrupted => {
                    self.on_interrupt_signal(changed.is_ok());
                }
                _ = sleep_until(grace), if self.interrupt_deadline.is_some() => {
                    return Outcome::InterruptTimedOut;
                }
                _ = sleep_until(quiet) => {
                    if let Some(outcome) = self.on_quiet(&mut stream).await {
                        return outcome;
                    }
                }
                _ = sleep_until(watchdog), if self.watchdog_armed() => {
                    return Outcome::NoResult(Some(format!("no output for {:?}", self.timeouts.silence)));
                }
                _ = became_true(&mut self.live.exited) => return Outcome::NoResult(None),
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }
}
