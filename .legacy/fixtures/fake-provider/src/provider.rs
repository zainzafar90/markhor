use std::io::Write;

use crate::control::{Barrier, Control};
use crate::counter::Counter;
use crate::provider_events::Turn;

pub struct Provider {
    seed: u64,
    turn: Option<Turn>,
    counter: Counter,
}

impl Provider {
    pub fn new(seed: u64, counter: Counter) -> Self {
        Self {
            seed,
            turn: None,
            counter,
        }
    }

    pub fn is_idle(&self) -> bool {
        self.turn.is_none()
    }

    pub fn handle(
        &mut self,
        control: Control,
        output: &mut impl Write,
        diagnostics: &mut impl Write,
    ) -> Result<bool, String> {
        let result = match control {
            Control::Submit {
                command_id,
                approval,
            } => self.submit(command_id, approval, diagnostics),
            Control::Release(barrier) => self.release(barrier, true, output, diagnostics),
            Control::DropAck => self.release(Barrier::BeforeAck, false, output, diagnostics),
            Control::Decide { request_id, allow } => {
                self.decide(request_id, allow, output, diagnostics)
            }
            Control::Quit if self.is_idle() => return Ok(true),
            Control::Quit => return Err("cannot quit with an active turn".into()),
            Control::Crash => std::process::exit(86),
        };
        result.map(|()| false)
    }

    fn next_id(&mut self) -> u64 {
        self.seed = self.seed.wrapping_add(0x9e3779b97f4a7c15);
        let mut value = self.seed;
        value = (value ^ (value >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
        value = (value ^ (value >> 27)).wrapping_mul(0x94d049bb133111eb);
        value ^ (value >> 31)
    }

    fn submit(
        &mut self,
        command_id: u64,
        approval: bool,
        diagnostics: &mut impl Write,
    ) -> Result<(), String> {
        if self.turn.is_some() {
            return Err("a turn is already active".into());
        }

        let turn = Turn {
            command_id,
            run_id: self.next_id(),
            request_id: self.next_id(),
            approval,
            barrier: Barrier::BeforeAccept,
        };
        turn.pause(diagnostics).map_err(|error| error.to_string())?;
        self.turn = Some(turn);
        Ok(())
    }

    fn release(
        &mut self,
        barrier: Barrier,
        publish_ack: bool,
        output: &mut impl Write,
        diagnostics: &mut impl Write,
    ) -> Result<(), String> {
        let turn = self.turn.as_mut().ok_or("no active turn")?;
        if turn.barrier != barrier {
            return Err("release does not match the current barrier".into());
        }

        let result = match barrier {
            Barrier::BeforeAccept => {
                turn.barrier = Barrier::BeforeAck;
                Ok(())
            }
            Barrier::BeforeAck => {
                let receipt = if publish_ack {
                    turn.event(output, "fake.ack", "")
                } else {
                    Ok(())
                };
                receipt.and_then(|()| {
                    turn.barrier = Barrier::BeforeEffect;
                    if turn.approval {
                        turn.barrier = Barrier::Approval;
                        let fields = format!(",\"request_id\":\"{}\"", turn.request_id);
                        turn.event(output, "fake.approval_requested", &fields)?;
                    }
                    Ok(())
                })
            }
            Barrier::Approval => return Err("an approval decision is required".into()),
            Barrier::BeforeEffect => self.counter.increment().map(|_| {
                turn.barrier = Barrier::AfterEffect;
            }),
            Barrier::AfterEffect => {
                let fields = format!(",\"counter\":{}", self.counter.value());
                turn.event(output, "fake.side_effect_result", &fields)
                    .map(|()| {
                        turn.barrier = Barrier::BeforeTerminal;
                    })
            }
            Barrier::BeforeTerminal => {
                turn.event(output, "fake.completed", ",\"outcome\":\"succeeded\"")
            }
        };
        result.map_err(|error| error.to_string())?;

        if barrier == Barrier::BeforeTerminal {
            self.turn = None;
            return Ok(());
        }

        turn.pause(diagnostics).map_err(|error| error.to_string())
    }

    fn decide(
        &mut self,
        request_id: u64,
        allow: bool,
        output: &mut impl Write,
        diagnostics: &mut impl Write,
    ) -> Result<(), String> {
        let turn = self.turn.as_mut().ok_or("no active turn")?;
        if turn.barrier != Barrier::Approval || turn.request_id != request_id {
            return Err("decision does not match the pending approval".into());
        }

        let fields = format!(",\"request_id\":\"{request_id}\",\"approved\":{allow}");
        turn.event(output, "fake.approval_resolved", &fields)
            .map_err(|error| error.to_string())?;
        if allow {
            turn.barrier = Barrier::BeforeEffect;
            return turn.pause(diagnostics).map_err(|error| error.to_string());
        }

        turn.event(output, "fake.completed", ",\"outcome\":\"denied\"")
            .map_err(|error| error.to_string())?;
        self.turn = None;
        Ok(())
    }
}
