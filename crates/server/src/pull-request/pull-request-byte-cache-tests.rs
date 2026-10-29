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
