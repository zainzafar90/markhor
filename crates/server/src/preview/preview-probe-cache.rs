use std::collections::HashMap;
use std::future::Future;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

/* answers kept this long are too old to reuse, and are dropped */
const KEEP: Duration = Duration::from_secs(10);

/* one probe per listener per window, however many panes ask */
pub struct ProbeCache<T> {
    fresh: Duration,
    seen: Mutex<HashMap<(u32, u16), (Instant, Option<T>)>>,
}

impl<T: Clone> ProbeCache<T> {
    pub fn new(fresh: Duration) -> Self {
        Self {
            fresh,
            seen: Mutex::new(HashMap::new()),
        }
    }

    pub async fn get_or_probe<F, Fut>(&self, key: (u32, u16), probe: F) -> Option<T>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Option<T>>,
    {
        if let Some((at, found)) = self.seen.lock().await.get(&key)
            && at.elapsed() < self.fresh
        {
            return found.clone();
        }

        let found = probe().await;
        let mut seen = self.seen.lock().await;

        seen.retain(|_, (at, _)| at.elapsed() < KEEP);
        seen.insert(key, (Instant::now(), found.clone()));

        found
    }
}

impl<T: Clone> Default for ProbeCache<T> {
    fn default() -> Self {
        Self::new(Duration::from_secs(1))
    }
}

#[cfg(test)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use super::*;

    async fn count(cache: &ProbeCache<u8>, key: (u32, u16), probes: &AtomicUsize) -> Option<u8> {
        cache
            .get_or_probe(key, || async {
                probes.fetch_add(1, Ordering::SeqCst);
                Some(7)
            })
            .await
    }

    #[tokio::test]
    async fn a_listener_is_probed_once_per_window_however_often_it_is_asked() {
        let cache = ProbeCache::new(Duration::from_millis(200));
        let probes = AtomicUsize::new(0);

        for _ in 0..5 {
            assert_eq!(count(&cache, (1, 5173), &probes).await, Some(7));
        }

        assert_eq!(probes.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_stale_answer_is_probed_again() {
        let cache = ProbeCache::new(Duration::from_millis(30));
        let probes = AtomicUsize::new(0);

        count(&cache, (1, 5173), &probes).await;
        tokio::time::sleep(Duration::from_millis(60)).await;
        count(&cache, (1, 5173), &probes).await;

        assert_eq!(probes.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn another_pid_or_port_is_its_own_listener_and_a_silent_one_is_remembered_too() {
        let cache: ProbeCache<u8> = ProbeCache::new(Duration::from_secs(5));
        let probes = AtomicUsize::new(0);

        count(&cache, (1, 5173), &probes).await;
        count(&cache, (2, 5173), &probes).await;
        count(&cache, (1, 3000), &probes).await;

        let silent = cache.get_or_probe((9, 9000), || async { None }).await;
        let again = cache.get_or_probe((9, 9000), || async { Some(1) }).await;

        assert_eq!(probes.load(Ordering::SeqCst), 3);
        assert_eq!(silent, None);
        assert_eq!(again, None);
    }
}
