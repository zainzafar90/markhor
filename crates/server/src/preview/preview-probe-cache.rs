use std::collections::HashMap;
use std::future::Future;
use std::time::{Duration, Instant};

use tokio::sync::Mutex;

const KEEP: Duration = Duration::from_secs(10);

type Key = (u32, u16);

/* an answer lasts as long as its listener; a miss only a moment */
enum Seen<T> {
    Answered(T),
    Missed(Instant),
}

pub struct ProbeCache<T> {
    fresh: Duration,
    seen: Mutex<HashMap<Key, Seen<T>>>,
}

impl<T: Clone> ProbeCache<T> {
    pub fn new(fresh: Duration) -> Self {
        Self {
            fresh,
            seen: Mutex::new(HashMap::new()),
        }
    }

    pub async fn get_or_probe<F, Fut>(&self, key: Key, probe: F) -> Option<T>
    where
        F: FnOnce() -> Fut,
        Fut: Future<Output = Option<T>>,
    {
        match self.seen.lock().await.get(&key) {
            Some(Seen::Answered(found)) => return Some(found.clone()),
            Some(Seen::Missed(at)) if at.elapsed() < self.fresh => return None,
            _ => {}
        }

        let found = probe().await;
        let mut seen = self.seen.lock().await;

        seen.retain(|_, entry| match entry {
            Seen::Answered(_) => true,
            Seen::Missed(at) => at.elapsed() < KEEP,
        });
        seen.insert(
            key,
            match &found {
                Some(found) => Seen::Answered(found.clone()),
                None => Seen::Missed(Instant::now()),
            },
        );

        found
    }

    /* a listener that left is probed afresh if it returns */
    pub async fn forget_unless(&self, listening: impl Fn(&Key) -> bool) {
        self.seen.lock().await.retain(|key, _| listening(key));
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
    async fn an_answering_listener_is_probed_once_however_often_it_is_asked() {
        let cache = ProbeCache::new(Duration::from_millis(20));
        let probes = AtomicUsize::new(0);

        for _ in 0..5 {
            assert_eq!(count(&cache, (1, 5173), &probes).await, Some(7));
            tokio::time::sleep(Duration::from_millis(10)).await;
        }

        assert_eq!(probes.load(Ordering::SeqCst), 1);
    }

    #[tokio::test]
    async fn a_miss_is_probed_again_once_stale_and_not_before() {
        let cache: ProbeCache<u8> = ProbeCache::new(Duration::from_millis(30));
        let probes = AtomicUsize::new(0);
        let miss = || async {
            probes.fetch_add(1, Ordering::SeqCst);
            None
        };

        cache.get_or_probe((1, 5173), miss).await;
        cache.get_or_probe((1, 5173), miss).await;
        assert_eq!(probes.load(Ordering::SeqCst), 1);

        tokio::time::sleep(Duration::from_millis(60)).await;
        cache.get_or_probe((1, 5173), miss).await;

        assert_eq!(probes.load(Ordering::SeqCst), 2);
    }

    #[tokio::test]
    async fn a_listener_that_left_is_probed_afresh_when_it_returns() {
        let cache = ProbeCache::new(Duration::from_secs(5));
        let probes = AtomicUsize::new(0);

        count(&cache, (1, 5173), &probes).await;
        count(&cache, (2, 3000), &probes).await;
        cache.forget_unless(|key| *key == (2, 3000)).await;
        count(&cache, (1, 5173), &probes).await;
        count(&cache, (2, 3000), &probes).await;

        assert_eq!(probes.load(Ordering::SeqCst), 3);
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
