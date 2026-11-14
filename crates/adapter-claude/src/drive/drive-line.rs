use tokio::time::Instant;

use super::background::log_refused_stop;
use super::fence::switches_plan;
use super::{Driver, Outcome};
use crate::parked_observe::track;
use crate::wire::{Frame, parse_frame};

impl Driver {
    pub(super) async fn on_line(&mut self, line: &str) -> Option<Outcome> {
        self.facts.saw_stdout = true;

        let frame = match parse_frame(line) {
            Ok(frame) => frame,
            Err(error) => {
                self.last_output = Instant::now();
                tracing::debug!(kind = ?error.classify(), "ignored unparsable claude stdout line");

                return None;
            }
        };

        /* a retry is the CLI waiting, not the agent working */
        if !matches!(&frame, Frame::System(system) if system.is_api_retry()) {
            self.last_output = Instant::now();
        }

        track(&mut self.carry, &frame);

        if self.waiting_wake && matches!(frame, Frame::Result(_) | Frame::UnreadableResult) {
            self.carry.wake_open = false;
            self.waiting_wake = false;

            if self.facts.interrupted || *self.interrupt.borrow() {
                self.facts.interrupted = true;

                return Some(Outcome::NoResult(None));
            }

            return Some(Outcome::WakeSettled);
        }

        if let Frame::ControlRequest(control) = frame {
            return self.on_control_request(control).await;
        }

        log_refused_stop(&frame);

        if let Some(outcome) = self.refused_settings(&frame) {
            return Some(outcome);
        }

        if !self.fence.admits(&frame) {
            return None;
        }

        let normalized = self.normalize(frame);

        self.plan_switched |= normalized.events.iter().any(switches_plan);
        self.track_tools(&normalized.events);

        for event in normalized.events {
            if self.events.send(event).await.is_err() {
                return Some(Outcome::ConsumerGone);
            }
        }

        normalized.stop.map(Outcome::Stopped)
    }
}
