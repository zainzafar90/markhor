use markhor_contract::agent_input_select::{Input, next_input};
use tokio::time::{Instant, sleep_until};

use crate::drive_state::{Driver, Outcome, Phase};
use crate::group::ProcessGroup;
use crate::warm_pi::StdoutLines;
use crate::wire::{STATE_ID, command_line};

impl Driver {
    /* lines outlive the turn when pi parks */
    pub async fn drive(&mut self, lines: &mut StdoutLines, group: &ProcessGroup) -> Outcome {
        let sender = self.events.clone();

        self.stdin.send(command_line(STATE_ID, "get_state"));

        loop {
            let watchdog = self.watchdog_deadline();
            let escalation = self.escalation_deadline();
            let reading = self.exited || !self.outbox_full();
            let watching = self.watchdog_armed() && reading;
            let dialog_expiry = self.next_dialog_expiry();

            tokio::select! {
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
                input = next_input(
                    self.timeouts.select,
                    self.decisions_open.then(|| self.channels.decisions.recv()),
                    self.answers_open.then(|| self.channels.answers.recv()),
                    self.steers_open.then(|| self.channels.steers.recv()),
                ) => match input {
                    Input::Decision(Some(decision)) => self.on_decision(decision),
                    Input::Decision(None) => self.decisions_open = false,
                    Input::Answer(Some(answer)) => self.on_answer(answer),
                    Input::Answer(None) => self.answers_open = false,
                    Input::Steer(Some(steer)) => self.on_steer(steer),
                    Input::Steer(None) => self.steers_open = false,
                },
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(dialog_expiry.unwrap_or(self.started)), if dialog_expiry.is_some() => {
                    self.expire_dialogs();
                }
                _ = sleep_until(self.settle_by), if self.phase == Phase::Settling => {
                    return self.settlement_expired();
                }
                _ = sleep_until(watchdog), if watching && self.phase != Phase::Settling => {
                    return Outcome::NoResult(Some(self.watchdog_reason()));
                }
                exit = group.leader_exit(), if !self.exited && group.owned() => match exit {
                    Ok(()) => {
                        tracing::debug!("pi leader exited");
                        self.exited = true;
                        group.kill();
                    }
                    Err(error) => return self.exit_unwatchable(&error),
                },
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.channels.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }

    /* never an exit: pi may still run */
    fn exit_unwatchable(&mut self, error: &std::io::Error) -> Outcome {
        tracing::error!(%error, "cannot watch pi's exit; its group is left alone");

        match self.phase {
            Phase::Settling => self.settlement_expired(),
            _ => Outcome::NoResult(Some("cannot watch the agent's exit".to_owned())),
        }
    }

    /* a settled run already has its result */
    fn stdout_closed(&mut self) -> Outcome {
        match self.phase {
            Phase::Settling => self.settlement_expired(),
            _ => Outcome::NoResult(None),
        }
    }
}
