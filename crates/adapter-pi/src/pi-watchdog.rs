use tokio::time::Instant;

use crate::drive_state::{Driver, Phase};

impl Driver {
    /* a person or an open tool holds it */
    pub fn watchdog_armed(&self) -> bool {
        !self.facts.interrupted && self.pending.is_empty() && self.normalizer.open_tools.is_empty()
    }

    pub fn watchdog_deadline(&self) -> Instant {
        match self.phase {
            Phase::Booting => self.started + self.timeouts.handshake,
            _ => self.last_output + self.timeouts.silence,
        }
    }

    pub fn watchdog_reason(&self) -> String {
        match self.phase {
            Phase::Booting => format!("no handshake within {:?}", self.timeouts.handshake),
            _ => format!("no output for {:?}", self.timeouts.silence),
        }
    }
}
