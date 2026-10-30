use markhor_contract::adapter::AdapterEvent;
use markhor_contract::run_end::RunNotice;

use super::{Normalizer, Step};
use crate::bus::Native;
use crate::failure::Failure;

const WARN_AT: u64 = 3;
const GIVE_UP_AT: u64 = 8;

impl Normalizer {
    /* retries are chatter, never watchdog activity */
    pub(crate) fn retry(&mut self, attempt: u64, failure: Failure) -> Step {
        let said = failure
            .text
            .clone()
            .unwrap_or_else(|| "provider error".to_owned());
        let mut step = Step::default();

        if attempt >= GIVE_UP_AT {
            let text = format!("OpenCode's provider kept retrying ({attempt} attempts): {said}");

            step.end = Some(Native::GaveUp(Failure {
                text: Some(text),
                reason: failure.reason,
            }));

            return step;
        }

        if attempt >= WARN_AT && !self.retry_warned {
            self.retry_warned = true;

            let text =
                format!("OpenCode's provider is failing; retrying (attempt {attempt}): {said}");

            step.events
                .push(AdapterEvent::Notice(RunNotice::retrying(text)));
        }

        step
    }
}
