use tokio::time::{Instant, sleep_until, timeout_at};

use crate::adapter::Timeouts;
use crate::group::ProcessGroup;
use crate::refresh_lock::SETTLE_MAX;

pub enum Escalation {
    Terminate(Instant),
    Kill(Instant),
}

#[cfg(test)]
#[path = "escalation-refresh-tests.rs"]
mod tests;

impl Escalation {
    pub async fn ready(at: Instant, group: &ProcessGroup) {
        sleep_until(at).await;

        if timeout_at(at + SETTLE_MAX, group.settle_refresh())
            .await
            .is_err()
        {
            tracing::warn!("claude refresh exceeded interrupt settlement deadline");
        }
    }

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
