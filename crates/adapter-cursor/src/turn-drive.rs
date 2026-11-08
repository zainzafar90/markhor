use markhor_contract::agent_stdout_lines::AgentLines;
use tokio::io::AsyncRead;
use tokio::time::{Instant, sleep_until};

use crate::ending::result_end;
use crate::group::ProcessGroup;
use crate::turn_state::{Driver, Escalation, Outcome};
use crate::wire::parse_frame;

impl Driver {
    pub async fn drive<R: AsyncRead + Unpin>(
        &mut self,
        lines: &mut AgentLines<R>,
        group: &ProcessGroup,
    ) -> Outcome {
        let sender = self.events.clone();

        loop {
            let watchdog = self.watchdog_deadline();
            let escalation = self.escalation_deadline();
            self.sync_drain_pause();
            let drain = self.drain_deadline();
            let reading = !self.outbox_full();
            let watching = self.watchdog_armed() && reading;

            tokio::select! {
                line = lines.next_line(), if reading => match line {
                    Ok(Some(line)) => {
                        if let Some(outcome) = self.on_line(&line) {
                            return outcome;
                        }
                    }
                    Ok(None) => return Outcome::NoResult(None),
                    Err(error) => {
                        tracing::warn!(%error, "cursor-agent stdout read failed");

                        return Outcome::NoResult(None);
                    }
                },
                permit = sender.reserve(), if !self.outbox.is_empty() => match permit {
                    Ok(permit) => {
                        /* a slow consumer is not the agent's silence */
                        if self.outbox_full() {
                            self.last_output = Instant::now();
                        }

                        if let Some(event) = self.outbox.pop_front() {
                            permit.send(event);
                        }
                    }
                    Err(_) => return Outcome::ConsumerGone,
                },
                changed = self.channels.interrupt.changed(), if self.interrupt_open && !self.facts.interrupted => {
                    self.on_interrupt_signal(changed.is_ok(), group);
                }
                _ = sleep_until(escalation), if self.escalation.is_some() => self.escalate(group),
                _ = sleep_until(drain), if self.drain_armed() => return Outcome::NoResult(None),
                _ = sleep_until(watchdog), if watching => {
                    return Outcome::NoResult(Some(self.watchdog_reason()));
                }
                exit = group.leader_exit(), if !self.exited() && group.owned() => match exit {
                    Ok(()) => {
                        tracing::debug!("cursor-agent leader exited");
                        self.exited_at = Some(Instant::now());
                        group.kill();
                    }
                    Err(error) => {
                        tracing::error!(%error, "cannot watch cursor-agent's exit; its group is left alone");

                        return Outcome::NoResult(Some("cannot watch the agent's exit".to_owned()));
                    }
                },
                _ = self.events.closed() => return Outcome::ConsumerGone,
                Err(_) = self.channels.shutdown.changed() => return Outcome::AdapterGone,
            }
        }
    }

    fn on_line(&mut self, line: &str) -> Option<Outcome> {
        let Some(frame) = parse_frame(line) else {
            tracing::debug!(
                bytes = line.len(),
                "cursor-agent stdout line is not a frame"
            );

            return None;
        };

        self.saw_frame = true;
        self.last_output = Instant::now();
        self.outbox.extend(self.normalizer.frame(frame));
        self.facts.saw_turn_output = self.normalizer.saw_output;

        let result = self.normalizer.result.as_ref()?;

        Some(Outcome::Result(result_end(
            result.is_error,
            &result.text,
            self.facts.interrupted,
        )))
    }

    /* Ctrl-C natively, then TERM and KILL on timers */
    fn on_interrupt_signal(&mut self, sender_alive: bool, group: &ProcessGroup) {
        if !sender_alive {
            self.interrupt_open = false;

            return;
        }

        if !*self.channels.interrupt.borrow_and_update() {
            return;
        }

        self.facts.interrupted = true;
        self.escalation = Some(Escalation::Terminate(
            Instant::now() + self.timeouts.interrupt_grace,
        ));
        group.interrupt();
    }

    fn escalate(&mut self, group: &ProcessGroup) {
        match self.escalation.take() {
            Some(Escalation::Terminate(_)) => {
                group.terminate();
                self.escalation = Some(Escalation::Kill(Instant::now() + self.timeouts.kill_grace));
            }
            Some(Escalation::Kill(_)) => group.kill(),
            None => {}
        }
    }
}
