use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStdout};
use tokio::time::{Instant, sleep_until};

use crate::drive_state::{Driver, Outcome, Phase};
use crate::group::ProcessGroup;
use crate::wire::{STATE_ID, command_line};

/* ponytail: polling; a tool detaching faster escapes */
const TOOL_SCAN: Duration = Duration::from_millis(200);

impl Driver {
    pub async fn drive(
        &mut self,
        stdout: ChildStdout,
        child: &mut Child,
        group: &ProcessGroup,
    ) -> Outcome {
        let mut lines = BufReader::new(stdout).lines();
        let sender = self.events.clone();
        let mut tool_scan_at = Instant::now();

        self.stdin.send(command_line(STATE_ID, "get_state"));

        loop {
            let watchdog = self.watchdog_deadline();
            let escalation = self.escalation_deadline();
            let reading = self.exited || !self.outbox_full();
            let watching = !self.facts.interrupted && self.pending.is_empty() && reading;
            let dialog_expiry = self.next_dialog_expiry();
            let scanning = !self.exited && self.normalizer.tools_running();

            tokio::select! {
                _ = sleep_until(tool_scan_at), if scanning => {
                    group.scan_tools().await;
                    tool_scan_at = Instant::now() + TOOL_SCAN;
                }
                line = lines.next_line(), if reading => match line {
                    Ok(Some(line)) => {
                        if let Some(outcome) = self.on_line(&line) {
                            return outcome;
                        }
                    }
                    Ok(None) => return self.stdout_closed(),
                    Err(error) => {
                        tracing::warn!(%error, "pi stdout read failed");

                        return self.stdout_closed();
                    }
                },
                permit = sender.reserve(), if !self.outbox.is_empty() => match permit {
                    Ok(permit) => {
                        /* a slow consumer is not pi's silence */
                        if self.outbox_full() {
                            self.last_output = Instant::now();
                        }

                        if let Some(event) = self.outbox.pop_front() {
                            permit.send(event);
                        }
                    }
                    Err(_) => return Outcome::ConsumerGone,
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
                    return self.finish(None);
                }
                _ = sleep_until(watchdog), if watching && self.phase != Phase::Settling => {
                    return Outcome::NoResult(Some(self.watchdog_reason()));
                }
                status = child.wait(), if !self.exited => {
                    tracing::debug!(?status, "pi leader exited");
                    self.exited = true;
                    group.leader_reaped();
                    group.kill();
                }
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.channels.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }

    /* a settled run already has its result */
    fn stdout_closed(&mut self) -> Outcome {
        match self.phase {
            Phase::Settling => self.finish(None),
            _ => Outcome::NoResult(None),
        }
    }
}
