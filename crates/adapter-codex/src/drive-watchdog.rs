use tokio::time::Instant;

use super::Driver;

impl Driver {
    /* a person or an open tool holds it */
    pub(super) fn watchdog_armed(&self) -> bool {
        !self.facts.interrupted && self.pending.is_empty() && !self.normalizer.working()
    }

    pub(super) fn watchdog_deadline(&self) -> Instant {
        if self.session.accepted() {
            return self.last_output + self.timeouts.silence;
        }

        self.started + self.timeouts.handshake
    }

    pub(super) fn watchdog_reason(&self) -> String {
        if self.session.accepted() {
            return format!("no output for {:?}", self.timeouts.silence);
        }

        format!("no handshake within {:?}", self.timeouts.handshake)
    }
}
