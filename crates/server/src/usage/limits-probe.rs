use std::collections::HashMap;
use std::path::Path;
use std::time::Duration;

use futures::future::join_all;
use markhor_contract::adapter::ProbeError;
use markhor_contract::harness::Harness;
use tokio::sync::Mutex;
use tokio::time::Instant;

use crate::adapter_select::Adapters;
use crate::probe_deadline::answer_within;
use crate::store::handle::Store;
use crate::usage::limits_record::record_limits;

/* at most one probe per agent per window */
pub const PROBE_EVERY: Duration = Duration::from_secs(300);

/* last attempt per agent, answered or not */
#[derive(Default)]
pub struct LimitsProbe {
    attempts: Mutex<HashMap<Harness, Instant>>,
}

pub fn probe_due(last: Option<Instant>, now: Instant) -> bool {
    last.is_none_or(|at| now.saturating_duration_since(at) >= PROBE_EVERY)
}

impl LimitsProbe {
    /* the lock is held while probing: single flight */
    pub async fn refresh(&self, store: &Store, adapters: &Adapters, cwd: &Path) {
        let mut attempts = self.attempts.lock().await;
        let now = Instant::now();
        let due: Vec<Harness> = adapters
            .harnesses()
            .into_iter()
            .filter(|harness| probe_due(attempts.get(harness).copied(), now))
            .collect();
        let asks = due.iter().filter_map(|harness| {
            let adapter = adapters.get(*harness)?.clone();

            attempts.insert(*harness, now);

            Some(async move {
                let answer = answer_within(adapter.probe_limits(cwd), "limits probe").await;

                (*harness, answer)
            })
        });
        let answers = join_all(asks.collect::<Vec<_>>()).await;

        for (harness, answer) in answers {
            match answer {
                Ok(observed) => record(store, harness, observed).await,
                Err(ProbeError::Unsupported) => {}
                Err(error) => {
                    tracing::info!(harness = harness.as_str(), %error, "limits probe gave nothing");
                }
            }
        }
    }
}

async fn record(
    store: &Store,
    harness: Harness,
    observed: markhor_contract::usage_limits::ObservedLimits,
) {
    let meta = store.meta();
    let written = store
        .write(move |tx| record_limits(tx, meta, (harness, None), observed))
        .await;

    if let Err(error) = written {
        tracing::warn!(harness = harness.as_str(), %error, "probed limits not stored");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_probe_is_due_first_and_then_every_five_minutes() {
        let now = Instant::now() + Duration::from_secs(3_600);
        let ago = |seconds| now.checked_sub(Duration::from_secs(seconds));

        assert!(probe_due(None, now));
        assert!(!probe_due(ago(10), now));
        assert!(!probe_due(ago(299), now));
        assert!(probe_due(ago(300), now));
        assert!(!probe_due(Some(now + Duration::from_secs(1)), now));
    }
}
