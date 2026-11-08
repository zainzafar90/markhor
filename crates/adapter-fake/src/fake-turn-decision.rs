use markhor_contract::adapter::{AdapterEvent, ApprovalAnswer, ApprovalDecision, TurnEndStatus};

use crate::fake_lock::lock;
use crate::fake_script::Step;
use crate::fake_turn::{Flow, Turn};

enum Waited {
    Decision(Option<ApprovalDecision>),
    Interrupt(bool),
}

impl Turn {
    /* other ids are recorded, then still waited past */
    pub(crate) async fn await_decision(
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
}
