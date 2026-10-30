use std::time::Duration;

use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};

use super::Cooldown;

#[tokio::test]
async fn rate_limits_block_even_a_concurrent_forced_read_during_cooldown() {
    let cooldown = Cooldown::default();
    let limited = PrFailure {
        class: PrFailureClass::GhRateLimited,
        reset_at: None,
    };

    assert_eq!(
        cooldown
            .read("site".into(), false, || async {
                Err::<u32, _>(limited.clone())
            })
            .await
            .unwrap_err(),
        limited
    );

    let (probe, forced) = tokio::join!(
        cooldown.read("site".into(), true, || async {
            tokio::time::sleep(Duration::from_millis(20)).await;

            Err::<u32, _>(limited.clone())
        }),
        cooldown.read("site".into(), true, || async { Ok(42) }),
    );

    assert_eq!(probe.unwrap_err(), limited);
    assert_eq!(forced.unwrap_err(), limited);
}
