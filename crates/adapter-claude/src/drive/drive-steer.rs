use markhor_contract::adapter::AdapterEvent;
use markhor_contract::usage::Usage;

use crate::drive::{Driver, Outcome};
use crate::normalize::{Normalized, Stop};
use crate::steer_held::Ending;
use crate::wire::{Frame, ResultFrame};

/* a now steer aborts the request it interrupts */
const STEER_ABORTS: [&str; 2] = ["aborted_streaming", "aborted_tools"];

impl Driver {
    /* the frame's events, steer boundaries applied */
    pub(in crate::drive) fn normalize(&mut self, frame: Frame) -> Normalized {
        let taken = self.steering.observe(&frame);
        let aborted = matches!(&frame, Frame::Result(result) if aborted_by_steer(result));
        let mut normalized = self.normalizer.frame(frame, self.facts.interrupted);
        let delivered = taken
            .delivered
            .into_iter()
            .map(|command_id| AdapterEvent::SteerDelivered { command_id });

        normalized.events.splice(0..0, delivered);

        let ending = match normalized.stop.take() {
            Some(Stop::Result(end)) => {
                let usage = take_usage(&mut normalized.events);

                /* a result closes every call */
                self.open_tools.clear();

                self.steering
                    .result(end, usage, aborted, self.facts.interrupted)
            }
            other => {
                normalized.stop = other;

                None
            }
        };

        if let Some(ending) = ending.or(taken.released) {
            normalized.stop = Some(stop_with_usage(ending, &mut normalized.events));
        }

        normalized
    }

    /* a held end is the turn's real end */
    pub(in crate::drive) async fn held_or(&mut self, otherwise: Outcome) -> Outcome {
        let Some(ending) = self.steering.release() else {
            return otherwise;
        };
        let mut events = Vec::new();
        let stop = stop_with_usage(ending, &mut events);

        for event in events {
            if self.events.send(event).await.is_err() {
                return Outcome::ConsumerGone;
            }
        }

        Outcome::Stopped(stop)
    }
}

fn stop_with_usage(ending: Ending, events: &mut Vec<AdapterEvent>) -> Stop {
    if let Some(usage) = ending.usage {
        events.insert(0, AdapterEvent::Usage(usage));
    }

    Stop::Result(ending.end)
}

fn aborted_by_steer(result: &ResultFrame) -> bool {
    result
        .terminal_reason
        .as_deref()
        .is_some_and(|reason| STEER_ABORTS.contains(&reason))
}

fn take_usage(events: &mut Vec<AdapterEvent>) -> Option<Usage> {
    let at = events
        .iter()
        .position(|event| matches!(event, AdapterEvent::Usage(_)))?;

    match events.remove(at) {
        AdapterEvent::Usage(usage) => Some(usage),
        _ => None,
    }
}
