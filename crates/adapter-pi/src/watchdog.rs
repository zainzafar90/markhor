use std::time::Duration;

use tokio::time::Instant;

use crate::drive_state::{Driver, Phase};

/* a running tool may stay quiet much longer */
const TOOL_SILENCE_FACTOR: u32 = 6;

impl Driver {
    fn silence(&self) -> Duration {
        match self.normalizer.open_tools.is_empty() {
            true => self.timeouts.silence,
            false => self.timeouts.silence * TOOL_SILENCE_FACTOR,
        }
    }

    pub fn watchdog_deadline(&self) -> Instant {
        match self.phase {
            Phase::Booting => self.started + self.timeouts.handshake,
            _ => self.last_output + self.silence(),
        }
    }

    pub fn watchdog_reason(&self) -> String {
        match self.phase {
            Phase::Booting => format!("no handshake within {:?}", self.timeouts.handshake),
            _ => format!("no output for {:?}", self.silence()),
        }
    }
}
