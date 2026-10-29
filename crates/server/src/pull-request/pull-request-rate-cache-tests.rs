use super::*;
use zenro_contract::pull_request_facts::PrFailureClass;

#[tokio::test]
async fn rate_limits_block_even_a_forced_read_during_cooldown() {
    let cache = TtlCache::<u8, u32>::new(4);
    let limited = PrFailure {
        class: PrFailureClass::GhRateLimited,
        reset_at: None,
    };

    assert_eq!(
        cache
            .get(
                1,
                false,
                |_| Duration::ZERO,
                || async { Err(limited.clone()) }
            )
            .await
            .unwrap_err(),
        limited
    );
    assert_eq!(
        cache
            .get(1, true, |_| Duration::ZERO, || async { Ok(42) })
            .await
            .unwrap_err(),
        limited
    );
}
