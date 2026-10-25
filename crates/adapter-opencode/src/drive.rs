use std::collections::HashMap;

use tokio::sync::{mpsc, watch};
use tokio::task::JoinHandle;
use tokio::time::{Instant, sleep_until};
use zenro_contract::adapter::{AdapterEvent, ApprovalDecision, QuestionAnswer};

use crate::adapter::Timeouts;
use crate::api::SessionApi;
use crate::approval_drive::next_from;
use crate::bus::Native;
use crate::ending::TurnFacts;
use crate::form::PendingForm;
use crate::http::{HttpError, Reply};
use crate::normalize::{Normalizer, Step};
use crate::recover::poll_prompt;
use crate::server::Live;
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
    pub timeouts: Timeouts,
    pub prompt: Option<PromptTask>,
    pub(crate) steering: Steering,
    pub anchor: Option<String>,
    pub reconcile_pending: bool,
    pub(crate) interrupt_open: bool,
    pub(crate) interrupt_sent: bool,
    pub(crate) interrupt_task: Option<JoinHandle<Result<bool, String>>>,
    pub(crate) interrupt_deadline: Option<Instant>,
    pub(crate) last_activity: Instant,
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
            timeouts,
            prompt: Some(prompt),
            steering,
            anchor: None,
            reconcile_pending: false,
            interrupt_open: true,
            interrupt_sent: false,
            interrupt_task: None,
            interrupt_deadline: None,
            last_activity: Instant::now(),
        }
    }

    pub async fn drive(&mut self, mut stream: EventStream) -> Outcome {
        loop {
            let watchdog = self.last_activity + self.timeouts.silence;
            let grace = self.interrupt_deadline.unwrap_or(watchdog);

            tokio::select! {
                next = stream.next() => {
                    let step = match next {
                        Ok(Some(event)) => match parse_frame(&event) {
                            Some(frame) => self.normalizer.frame(frame),
                            None => continue,
                        },
                        Ok(None) | Err(_) => match self.recover().await {
                            Ok((fresh, step)) => {
                                stream = fresh;

                                if let Some(outcome) = self.apply_missed().await {
                                    return outcome;
                                }

                                step
                            }
                            Err(reason) => return Outcome::NoResult(reason),
                        },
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
                    self.on_decision(decision);
                }
                answer = next_from(&mut self.answers), if self.answers.is_some() => {
                    self.on_answer(answer);
                }
                changed = self.interrupt.changed(), if self.interrupt_open && !self.facts.interrupted => {
                    self.on_interrupt_signal(changed.is_ok());
                }
                _ = sleep_until(grace), if self.interrupt_deadline.is_some() => {
                    return Outcome::InterruptTimedOut;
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

    pub async fn apply(&mut self, mut step: Step) -> Option<Outcome> {
        if step.relevant {
            self.last_activity = Instant::now();
            self.facts.saw_output = true;
        }

        if step.end.is_some() && self.normalizer.degraded {
            match self.reconcile().await {
                Ok(last) => step.events.extend(last.events),
                Err(reason) => return Some(Outcome::NoResult(Some(reason))),
            }
        }

        if let Some(ask) = step.ask.take() {
            self.on_ask(ask);
        }

        for event in step.events {
            if self.events.send(event).await.is_err() {
                return Some(Outcome::ConsumerGone);
            }
        }

        self.settle_step(step.steer, step.end).await
    }
}

/* false when the sender is gone */
pub async fn became_true(flag: &mut watch::Receiver<bool>) -> bool {
    flag.wait_for(|value| *value).await.is_ok()
}
