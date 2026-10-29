use std::sync::atomic::{AtomicUsize, Ordering};

use super::*;

#[tokio::test]
async fn a_large_value_is_served_but_never_kept_past_the_byte_budget() {
    let cache = TtlCache::<u8, String>::new(2);
    let calls = AtomicUsize::new(0);

    for _ in 0..2 {
        let value = cache
            .get(
                1,
                false,
                |_| Duration::from_secs(60),
                || async {
                    calls.fetch_add(1, Ordering::SeqCst);

                    Ok("x".repeat(9 * 1024 * 1024))
                },
            )
            .await
            .unwrap();

        assert_eq!(value.len(), 9 * 1024 * 1024);
    }

    assert_eq!(calls.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn oversized_results_are_shared_with_waiters_but_not_later_callers() {
    for force in [false, true] {
        let cache = TtlCache::<u8, String>::new(2);
        let calls = AtomicUsize::new(0);
        let ask = || {
            cache.get(
                1,
                force,
                |_| Duration::from_secs(60),
                || async {
                    calls.fetch_add(1, Ordering::SeqCst);
                    tokio::task::yield_now().await;

                    Ok("x".repeat(9 * 1024 * 1024))
                },
            )
        };
        let (first, second, third) = tokio::join!(ask(), ask(), ask());
        let (first, second, third) = (first.unwrap(), second.unwrap(), third.unwrap());

        assert_eq!(first.len(), 9 * 1024 * 1024);
        assert!(Arc::ptr_eq(&first, &second));
        assert!(Arc::ptr_eq(&first, &third));
        assert_eq!(calls.load(Ordering::SeqCst), 1);
        assert_eq!(cache.len(), 0);

        let later = ask().await.unwrap();

        assert_eq!(later.len(), 9 * 1024 * 1024);
        assert!(!Arc::ptr_eq(&first, &later));
        assert_eq!(calls.load(Ordering::SeqCst), 2);
    }
}
