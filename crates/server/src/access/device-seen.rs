use std::collections::HashMap;
use std::path::Path;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use tokio::task::spawn_blocking;
use tokio::time::{MissedTickBehavior, interval};

use crate::access::device_record::Device;
use crate::access::device_store::change_if;
use crate::server_app::App;
use crate::sync::poison_lock::lock;

pub const SEEN_EVERY_SECS: u64 = 60;

pub fn seen_is_stale(last_seen_unix: Option<u64>, now: u64) -> bool {
    last_seen_unix.is_none_or(|last| now.saturating_sub(last) >= SEEN_EVERY_SECS)
}

/* pending last-seen times; requests never touch disk */
#[derive(Default)]
pub struct SeenBook {
    pending: Mutex<HashMap<String, u64>>,
}

impl SeenBook {
    /* memory only; `stored` is what file says */
    pub fn note(&self, device_id: &str, stored: Option<u64>, now: u64) {
        let mut pending = lock(&self.pending);
        let known = pending.get(device_id).copied().max(stored);

        if seen_is_stale(known, now) {
            pending.insert(device_id.to_owned(), now);
        }
    }

    pub fn overlay(&self, devices: &mut [Device]) {
        let pending = lock(&self.pending);

        for device in devices {
            if let Some(&seen) = pending.get(&device.device_id) {
                device.last_seen_unix = device.last_seen_unix.max(Some(seen));
            }
        }
    }

    /* staleness rechecked under file lock; no-op writes nothing */
    pub fn flush(&self, data_dir: &Path) -> Result<(), String> {
        let taken = std::mem::take(&mut *lock(&self.pending));

        if taken.is_empty() {
            return Ok(());
        }

        change_if(data_dir, |file| {
            let mut changed = false;

            for device in &mut file.devices {
                let Some(&seen) = taken.get(&device.device_id) else {
                    continue;
                };

                if seen_is_stale(device.last_seen_unix, seen) {
                    device.last_seen_unix = Some(seen);
                    changed = true;
                }
            }

            Ok(((), changed))
        })
        .inspect_err(|_| self.requeue(&taken))
    }

    fn requeue(&self, taken: &HashMap<String, u64>) {
        let mut pending = lock(&self.pending);

        for (id, &seen) in taken {
            let slot = pending.entry(id.clone()).or_insert(seen);

            *slot = (*slot).max(seen);
        }
    }
}

async fn flush_off_path(app: &Arc<App>) {
    let held = app.clone();

    match spawn_blocking(move || held.seen.flush(&held.data_dir)).await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::warn!(%error, "cannot save when devices were seen; retrying"),
        Err(error) => tracing::error!(%error, "device last-seen flush task failed"),
    }
}

/* every minute and at shutdown, not per request */
pub async fn run_seen_flush(app: Arc<App>) {
    let mut shutdown = app.shutdown.clone();
    let mut tick = interval(Duration::from_secs(SEEN_EVERY_SECS));

    tick.set_missed_tick_behavior(MissedTickBehavior::Skip);
    tick.tick().await;

    loop {
        tokio::select! {
            _ = tick.tick() => flush_off_path(&app).await,
            _ = shutdown.changed() => break,
        }
    }

    flush_off_path(&app).await;
}

#[cfg(test)]
#[path = "device-seen-tests.rs"]
mod tests;
