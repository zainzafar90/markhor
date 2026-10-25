use tokio::time::Instant;

use super::Driver;

impl Driver {
    pub(super) fn watchdog_armed(&self) -> bool {
        !self.facts.interrupted && !self.approvals.is_pending()
    }

    fn silence_only(&self) -> bool {
        self.warm || self.normalizer.saw_init()
    }

    pub(super) fn watchdog_deadline(&self) -> Instant {
        if let Some(settle) = self.steering.settle(self.carry.reports_lifecycle) {
            return self.last_output + settle;
        }

        if self.silence_only() {
            return self.last_output + self.timeouts.silence;
        }

        self.started + self.timeouts.init
    }

    pub(super) fn watchdog_reason(&self) -> String {
        if self.silence_only() {
            return format!("no output for {:?}", self.timeouts.silence);
        }

        format!("no init frame within {:?}", self.timeouts.init)
    }
}
