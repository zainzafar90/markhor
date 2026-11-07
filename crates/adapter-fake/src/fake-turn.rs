use std::collections::VecDeque;
use std::sync::{Arc, Mutex};

use markhor_contract::adapter::{
    AdapterEvent, ApprovalAnswer, ApprovalDecision, QuestionAnswer, TurnEndStatus, TurnRequest,
};
use tokio::sync::{mpsc, watch};

use crate::fake_barriers::Barriers;
use crate::fake_child::ChildGroup;
use crate::fake_lock::lock;
use crate::fake_script::{Script, Step};
use crate::fake_warm::ParkOnEnd;

const FAKE_MODEL: &str = "fake-model";

pub struct Turn {
    pub request: TurnRequest,
    pub events: mpsc::Sender<AdapterEvent>,
    pub interrupt: watch::Receiver<bool>,
    pub decisions: Option<mpsc::Receiver<ApprovalDecision>>,
    pub received: Arc<Mutex<Vec<ApprovalDecision>>>,
    pub answers: Option<mpsc::Receiver<QuestionAnswer>>,
    pub received_answers: Arc<Mutex<Vec<QuestionAnswer>>>,
    pub barriers: Arc<Barriers>,
    pub sent_output: bool,
    pub child: Option<ChildGroup>,
    /* set when the request keeps it warm */
    pub park: Option<ParkOnEnd>,
    pub native_turns: bool,
}

pub enum Flow {
    Continue,
    Branch(Vec<Step>),
    Stop,
}

enum Waited {
    Decision(Option<ApprovalDecision>),
    Interrupt(bool),
}

impl Turn {
    /* returns the child it did not park */
    pub async fn play(mut self, script: Script) -> Option<ChildGroup> {
        self.play_steps(script).await;

        self.child.take()
    }

    async fn play_steps(&mut self, script: Script) {
        let mut steps: VecDeque<Step> = script.steps.into();

        while let Some(step) = steps.pop_front() {
            match self.run_step(step).await {
                Flow::Continue => {}
                Flow::Branch(branch) => {
                    for step in branch.into_iter().rev() {
                        steps.push_front(step);
                    }
                }
                Flow::Stop => return,
            }
        }

        self.exit_without_ended().await;
    }

    async fn run_step(&mut self, step: Step) -> Flow {
        match step {
            Step::Delay(duration) => self.wait_or_interrupt(tokio::time::sleep(duration)).await,
            Step::Barrier(point) => {
                let barriers = self.barriers.clone();

                self.wait_or_interrupt(barriers.reach(point)).await
            }
            Step::Hang => self.wait_or_interrupt(std::future::pending()).await,
            Step::Stream { deltas, every } => self.stream(deltas, every).await,
            Step::Think { deltas, every } => self.think(deltas, every).await,
            Step::SessionStarted => {
                let forked = self.request.cut.as_ref();
                let event = AdapterEvent::SessionStarted {
                    native_session_id: forked.map_or_else(
                        || self.request.native_session_id.clone(),
                        |cut| cut.new_session_id.clone(),
                    ),
                    model: self.request.model.clone().unwrap_or(FAKE_MODEL.to_owned()),
                };

                self.send(event).await
            }
            Step::Emit(event) => self.send(event).await,
            Step::AwaitDecision {
                native_id,
                allow,
                deny,
                confirms_session,
            } => {
                self.await_decision(&native_id, (allow, deny), confirms_session)
                    .await
            }
            Step::AwaitAnswer { native_id } => self.await_answer(&native_id).await,
            Step::DropDecisions => {
                self.decisions = None;

                Flow::Continue
            }
            Step::DropAnswers => {
                self.answers = None;

                Flow::Continue
            }
            Step::CrashBeforeOutput | Step::CrashMidOutput => {
                self.exit_without_ended().await;

                Flow::Stop
            }
        }
    }

    /* other ids are recorded, then still waited past */
    async fn await_decision(
        &mut self,
        native_id: &str,
        (allow, deny): (Vec<Step>, Vec<Step>),
        confirms_session: bool,
    ) -> Flow {
        loop {
            let Some(decisions) = self.decisions.as_mut() else {
                self.exit_without_ended().await;

                return Flow::Stop;
            };
            let interrupt = &mut self.interrupt;
            let waited = tokio::select! {
                decision = decisions.recv() => Waited::Decision(decision),
                requested = async { interrupt.wait_for(|requested| *requested).await.is_ok() } => {
                    Waited::Interrupt(requested)
                }
            };

            match waited {
                Waited::Decision(Some(decision)) => {
                    lock(&self.received).push(decision.clone());

                    if decision.native_id != native_id {
                        continue;
                    }

                    if confirms_session && decision.answer == ApprovalAnswer::AllowSession {
                        let granted = AdapterEvent::ApprovalSessionGranted {
                            native_id: native_id.to_owned(),
                        };

                        if matches!(self.send(granted).await, Flow::Stop) {
                            return Flow::Stop;
                        }
                    }

                    return Flow::Branch(if decision.answer.allows() {
                        allow
                    } else {
                        deny
                    });
                }
                Waited::Decision(None) => self.decisions = None,
                Waited::Interrupt(requested) => {
                    if requested {
                        self.end(TurnEndStatus::Interrupted, None).await;
                    }

                    return Flow::Stop;
                }
            }
        }
    }

    pub async fn wait_or_interrupt(&mut self, wait: impl Future<Output = ()>) -> Flow {
        let interrupt = &mut self.interrupt;
        let requested = tokio::select! {
            () = wait => return Flow::Continue,
            requested = async { interrupt.wait_for(|requested| *requested).await.is_ok() } => requested,
        };

        if requested {
            self.end(TurnEndStatus::Interrupted, None).await;
        }

        Flow::Stop
    }

    pub async fn send(&mut self, event: AdapterEvent) -> Flow {
        let ended = matches!(event, AdapterEvent::Ended { .. });

        if !self.report_native_turn(&event).await {
            return Flow::Stop;
        }

        self.park_if_completed(&event).await;

        if self.events.send(event).await.is_err() || ended {
            return Flow::Stop;
        }

        self.sent_output = true;

        Flow::Continue
    }
}
