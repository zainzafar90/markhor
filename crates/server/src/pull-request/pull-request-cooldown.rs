use std::collections::HashMap;
use std::future::Future;
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};
use tokio::sync::Mutex;

use crate::pull_request::time::parse_iso;

const UNKNOWN_RESET_DELAY: Duration = Duration::from_secs(60);

type Slot = Arc<Mutex<Option<Limited>>>;

struct Limited {
    at: Instant,
    until: Instant,
    failure: PrFailure,
}

impl Limited {
    fn new(failure: PrFailure) -> Self {
        let at = Instant::now();
        let epoch = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |elapsed| elapsed.as_secs());

        Self {
            at,
            until: at
                .checked_add(reset_delay(&failure, epoch))
                .unwrap_or(at + UNKNOWN_RESET_DELAY),
            failure,
        }
    }
}

#[derive(Default)]
pub struct Cooldown {
    scopes: Mutex<HashMap<String, Slot>>,
}

impl Cooldown {
    pub async fn read<V, Fut>(
        &self,
        scope: String,
        force: bool,
        load: impl FnOnce() -> Fut,
    ) -> Result<V, PrFailure>
    where
        Fut: Future<Output = Result<V, PrFailure>>,
    {
        let asked = Instant::now();
        let slot = self.slot(scope).await;
        let mut held = slot.lock().await;

        if let Some(limited) = held
            .as_ref()
            .filter(|limited| limited.until > Instant::now())
        {
            if !force || limited.at >= asked {
                return Err(limited.failure.clone());
            }

            /* forced recovery probes stay single flight */
            let result = load().await;

            match &result {
                Ok(_) => *held = None,
                Err(failure) if failure.class == PrFailureClass::GhRateLimited => {
                    *held = Some(Limited::new(failure.clone()));
                }
                Err(_) => {
                    if let Some(limited) = held.as_mut() {
                        limited.at = Instant::now();
                    }
                }
            }

            return result;
        }

        *held = None;
        drop(held);

        let result = load().await;

        if let Some(limited) = limited_failure(&result) {
            *slot.lock().await = Some(limited);
        }

        result
    }

    async fn slot(&self, scope: String) -> Slot {
        let mut scopes = self.scopes.lock().await;

        scopes.retain(|_, slot| {
            Arc::strong_count(slot) > 1
                || slot.try_lock().map_or(true, |held| {
                    held.as_ref()
                        .is_some_and(|limited| limited.until > Instant::now())
                })
        });

        scopes.entry(scope).or_default().clone()
    }
}

fn limited_failure<V>(result: &Result<V, PrFailure>) -> Option<Limited> {
    result
        .as_ref()
        .err()
        .filter(|failure| failure.class == PrFailureClass::GhRateLimited)
        .map(|failure| Limited::new(failure.clone()))
}

fn reset_delay(failure: &PrFailure, epoch: u64) -> Duration {
    failure
        .reset_at
        .as_deref()
        .and_then(parse_iso)
        .and_then(|reset| u64::try_from(reset).ok())
        .map_or(UNKNOWN_RESET_DELAY, |reset| {
            Duration::from_secs(reset.saturating_sub(epoch))
        })
}

#[cfg(test)]
#[path = "pull-request-cooldown-tests.rs"]
mod tests;

#[cfg(test)]
#[path = "pull-request-rate-cache-tests.rs"]
mod rate_tests;

#[cfg(test)]
#[path = "pull-request-cooldown-probe-tests.rs"]
mod probe_tests;
