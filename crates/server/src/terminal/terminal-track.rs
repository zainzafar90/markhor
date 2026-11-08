use std::sync::Mutex;
use std::time::Duration;

use crate::sync::poison_lock::lock;
use crate::terminal::end::attached_groups;

/* sample after output, never on a timer */
pub const SAMPLE_DELAY: Duration = Duration::from_millis(500);

/* groups last seen on the tty; they lose it when the shell exits */
#[derive(Default)]
pub struct Tracked {
    groups: Mutex<Vec<u32>>,
    #[cfg(test)]
    samples: std::sync::atomic::AtomicUsize,
}

impl Tracked {
    pub async fn sample(&self, tty: &str) {
        #[cfg(test)]
        self.samples
            .fetch_add(1, std::sync::atomic::Ordering::Relaxed);

        match attached_groups(tty).await {
            Ok(seen) => *lock(&self.groups) = seen,
            Err(error) => tracing::warn!(%error, "terminal groups not sampled"),
        }
    }

    pub fn groups(&self) -> Vec<u32> {
        lock(&self.groups).clone()
    }

    #[cfg(test)]
    pub fn samples(&self) -> usize {
        self.samples.load(std::sync::atomic::Ordering::Relaxed)
    }
}
