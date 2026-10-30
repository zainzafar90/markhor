use std::sync::Arc;
use std::sync::atomic::{AtomicU32, Ordering};
use std::time::Duration;

use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};

use super::TtlCache;

const LONG: Duration = Duration::from_secs(60);

async fn counted(cache: &TtlCache<u8, u32>, calls: &Arc<AtomicU32>, force: bool) -> u32 {
    let calls = calls.clone();
    let value = cache
        .get(
            1,
            force,
            |_| LONG,
            || async move { Ok(calls.fetch_add(1, Ordering::SeqCst) + 1) },
        )
        .await
        .unwrap();

    *value
}

#[tokio::test]
async fn a_fresh_read_is_served_without_calling_again() {
    let cache = TtlCache::new(4);
    let calls = Arc::new(AtomicU32::new(0));

    assert_eq!(counted(&cache, &calls, false).await, 1);
    assert_eq!(counted(&cache, &calls, false).await, 1);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_forced_read_calls_again_even_while_fresh() {
    let cache = TtlCache::new(4);
    let calls = Arc::new(AtomicU32::new(0));

    counted(&cache, &calls, false).await;

    assert_eq!(counted(&cache, &calls, true).await, 2);
}

#[tokio::test]
async fn an_expired_read_calls_again() {
    let cache = TtlCache::new(4);
    let calls = Arc::new(AtomicU32::new(0));
    let short = |_: &u32| Duration::ZERO;

    for _ in 0..2 {
        let calls = calls.clone();

        cache
            .get(1, false, short, || async move {
                Ok(calls.fetch_add(1, Ordering::SeqCst))
            })
            .await
            .unwrap();
    }

    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn two_devices_asking_at_once_share_one_call_even_when_both_force() {
    let cache = Arc::new(TtlCache::new(4));
    let calls = Arc::new(AtomicU32::new(0));
    let ask = |force: bool| {
        let cache = cache.clone();
        let calls = calls.clone();

        tokio::spawn(async move {
            cache
                .get(
                    1,
                    force,
                    |_: &u32| LONG,
                    || async move {
                        tokio::time::sleep(Duration::from_millis(80)).await;

                        Ok(calls.fetch_add(1, Ordering::SeqCst) + 1)
                    },
                )
                .await
                .unwrap()
        })
    };
    let (first, second) = (ask(true), ask(true));
    let (first, second) = (first.await.unwrap(), second.await.unwrap());

    assert_eq!(*first, *second);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn a_failed_read_is_not_kept_and_the_next_ask_tries_again() {
    let cache: TtlCache<u8, u32> = TtlCache::new(4);
    let failure = || PrFailure {
        class: PrFailureClass::GhTimeout,
        reset_at: None,
    };
    let first = cache
        .get(1, false, |_| LONG, || async { Err(failure()) })
        .await;
    let second = cache.get(1, false, |_| LONG, || async { Ok(7) }).await;

    assert_eq!(first.unwrap_err().class, PrFailureClass::GhTimeout);
    assert_eq!(*second.unwrap(), 7);
}

#[tokio::test]
async fn two_devices_waiting_on_a_failing_read_share_its_failure() {
    let cache = Arc::new(TtlCache::<u8, u32>::new(4));
    let calls = Arc::new(AtomicU32::new(0));
    let ask = || {
        let cache = cache.clone();
        let calls = calls.clone();

        tokio::spawn(async move {
            cache
                .get(
                    1,
                    false,
                    |_: &u32| LONG,
                    || async move {
                        tokio::time::sleep(Duration::from_millis(80)).await;
                        calls.fetch_add(1, Ordering::SeqCst);

                        Err(PrFailure {
                            class: PrFailureClass::GhTimeout,
                            reset_at: None,
                        })
                    },
                )
                .await
        })
    };
    let (first, second) = (ask(), ask());
    let (first, second) = (first.await.unwrap(), second.await.unwrap());

    assert_eq!(first.unwrap_err().class, PrFailureClass::GhTimeout);
    assert_eq!(second.unwrap_err().class, PrFailureClass::GhTimeout);
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn keys_asked_while_every_slot_is_in_flight_do_not_outgrow_the_capacity() {
    let cache = Arc::new(TtlCache::<u8, u32>::new(2));
    let ask = |key: u8| {
        let cache = cache.clone();

        tokio::spawn(async move {
            cache
                .get(
                    key,
                    false,
                    |_| LONG,
                    || async move {
                        tokio::time::sleep(Duration::from_millis(100)).await;

                        Ok(u32::from(key))
                    },
                )
                .await
                .unwrap()
        })
    };
    let asked: Vec<_> = (0..6).map(ask).collect();

    tokio::time::sleep(Duration::from_millis(30)).await;

    assert!(cache.len() <= 2, "{} slots held", cache.len());

    for (key, each) in asked.into_iter().enumerate() {
        assert_eq!(*each.await.unwrap(), key as u32);
    }
}

#[tokio::test]
async fn the_cache_never_holds_more_keys_than_its_capacity() {
    let cache: TtlCache<u8, u32> = TtlCache::new(3);

    for key in 0..10 {
        cache
            .get(key, false, |_| LONG, || async { Ok(1) })
            .await
            .unwrap();
    }

    assert_eq!(cache.len(), 3);
}
