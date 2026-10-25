use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStdout};
use tokio::time::sleep_until;
use zenro_contract::adapter::AdapterEvent;

use crate::drive_state::{Driver, Outcome, Phase};
use crate::group::ProcessGroup;
use crate::wire::{STATE_ID, command_line};

impl Driver {
    pub async fn drive(
        &mut self,
        stdout: ChildStdout,
        child: &mut Child,
        group: &ProcessGroup,
    ) -> Outcome {
        let mut lines = BufReader::new(stdout).lines();

        self.stdin.send(command_line(STATE_ID, "get_state"));

        loop {
            let watchdog = self.watchdog_deadline();
            let escalation = self.escalation_deadline();
            let watching = !self.facts.interrupted && self.pending.is_empty();
            let dialog_expiry = self.next_dialog_expiry();

            tokio::select! {
                line = lines.next_line() => match line {
                    Ok(Some(line)) => {
                        if let Some(outcome) = self.on_line(&line).await {
                            return outcome;
                        }
                    }
                    Ok(None) => return self.stdout_closed().await,
                    Err(error) => {
                        tracing::warn!(%error, "pi stdout read failed");

                        return self.stdout_closed().await;
                    }
                },
                written = &mut self.prompt_written, if self.prompt_ack.is_none() && !self.written_known => {
                    self.facts.prompt_sent = written.unwrap_or(false);
                    self.written_known = true;
                }
                changed = self.channels.interrupt.changed(), if self.interrupt_open && !self.facts.interrupted => {
                    self.on_interrupt_signal(changed.is_ok());
                }
                decision = self.channels.decisions.recv(), if self.decisions_open => match decision {
                    Some(decision) => self.on_decision(decision),
                    None => self.decisions_open = false,
                },
                answer = self.channels.answers.recv(), if self.answers_open => match answer {
                    Some(answer) => self.on_answer(answer),
                    None => self.answers_open = false,
                },
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(dialog_expiry.unwrap_or(self.started)), if dialog_expiry.is_some() => {
                    self.expire_dialogs();
                }
                _ = sleep_until(self.settle_by), if self.phase == Phase::Settling => {
                    return self.finish(None).await;
                }
                _ = sleep_until(watchdog), if watching && self.phase != Phase::Settling => {
                    return Outcome::NoResult(Some(self.watchdog_reason()));
                }
                status = child.wait(), if !self.exited => {
                    tracing::debug!(?status, "pi leader exited");
                    self.exited = true;
                    group.kill();
                }
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.channels.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }

    pub async fn emit(&self, events: Vec<AdapterEvent>) -> bool {
        for event in events {
            if self.events.send(event).await.is_err() {
                return false;
            }
        }

        true
    }

    /* a settled run already has its result */
    async fn stdout_closed(&mut self) -> Outcome {
        match self.phase {
            Phase::Settling => self.finish(None).await,
            _ => Outcome::NoResult(None),
        }
    }
}
