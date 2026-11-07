use tokio::time::Instant;

use crate::drive::{Driver, Outcome};
use crate::normalize::Step;

impl Driver {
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
            self.on_ask(ask).await;
        }

        self.track_shells(step.shell.take(), &step.events);

        for event in step.events {
            if self.events.send(event).await.is_err() {
                return Some(Outcome::ConsumerGone);
            }
        }

        self.settle_step(step.steer, step.end).await
    }
}
