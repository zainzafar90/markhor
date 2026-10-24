use tokio::time::Instant;

use crate::adapter::Timeouts;
use crate::group::ProcessGroup;

pub enum Escalation {
    Terminate(Instant),
    Kill(Instant),
}

impl Escalation {
    pub fn after_interrupt(timeouts: &Timeouts) -> Self {
        Self::Terminate(Instant::now() + timeouts.interrupt_grace)
    }

    pub fn deadline(&self) -> Instant {
        match self {
            Self::Terminate(at) | Self::Kill(at) => *at,
        }
    }

    pub fn fire(&self, group: &ProcessGroup, timeouts: &Timeouts) -> Option<Self> {
        match self {
            Self::Terminate(_) => {
                group.terminate();

                Some(Self::Kill(Instant::now() + timeouts.kill_grace))
            }
            Self::Kill(_) => {
                group.kill();

                None
            }
        }
    }
}
