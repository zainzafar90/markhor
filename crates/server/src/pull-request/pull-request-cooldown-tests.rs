use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use markhor_contract::pull_request_facts::{PrFailure, PrFailureClass};

use super::Cooldown;

fn limited() -> PrFailure {
    PrFailure {
        class: PrFailureClass::GhRateLimited,
        reset_at: None,
    }
}

#[tokio::test]
async fn a_limit_blocks_other_keys_and_sections_in_its_scope() {
    let cooldown = Cooldown::default();
    let failed = cooldown
        .read("github/site".into(), false, || async {
            Err::<u32, _>(limited())
        })
        .await;
    let other = cooldown
        .read("github/site".into(), false, || async { Ok(42) })
        .await;
    let unrelated = cooldown
        .read("github/other".into(), false, || async { Ok(7) })
        .await;

    assert_eq!(failed.unwrap_err(), limited());
    assert_eq!(other.unwrap_err(), limited());
    assert_eq!(unrelated.unwrap(), 7);
}

#[tokio::test]
async fn a_forced_success_clears_the_scope_for_every_section() {
    let cooldown = Cooldown::default();

    cooldown
        .read("site".into(), false, || async { Err::<u32, _>(limited()) })
        .await
        .unwrap_err();

    let recovered = cooldown
        .read("site".into(), true, || async { Ok(42) })
        .await;
    let other = cooldown
        .read("site".into(), false, || async { Ok(7) })
        .await;

    assert_eq!(recovered.unwrap(), 42);
    assert_eq!(other.unwrap(), 7);
}

#[tokio::test]
async fn concurrent_forced_sections_share_one_failed_probe() {
    let cooldown = Cooldown::default();
    let calls = AtomicUsize::new(0);

    cooldown
        .read("site".into(), false, || async { Err::<u32, _>(limited()) })
        .await
        .unwrap_err();

    let probe = || async {
        calls.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(20)).await;

        Err::<u32, _>(limited())
    };
    let (first, second) = tokio::join!(
        cooldown.read("site".into(), true, probe),
        cooldown.read("site".into(), true, probe),
    );

    assert_eq!(first.unwrap_err(), limited());
    assert_eq!(second.unwrap_err(), limited());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn an_elapsed_reset_time_allows_other_sections_to_retry() {
    let cooldown = Cooldown::default();
    let expired = PrFailure {
        reset_at: Some("1970-01-01T00:00:00Z".into()),
        ..limited()
    };

    cooldown
        .read("site".into(), false, || async { Err::<u32, _>(expired) })
        .await
        .unwrap_err();

    assert_eq!(
        cooldown
            .read("site".into(), false, || async { Ok(42) })
            .await
            .unwrap(),
        42
    );
}

#[tokio::test]
async fn a_late_success_cannot_clear_a_newer_rate_limit() {
    let cooldown = Cooldown::default();
    let (send, receive) = tokio::sync::oneshot::channel();
    let (success, failure) = tokio::join!(
        cooldown.read("site".into(), false, || async {
            receive.await.unwrap();

            Ok(42)
        }),
        async {
            let failure = cooldown
                .read("site".into(), false, || async { Err::<u32, _>(limited()) })
                .await;

            send.send(()).unwrap();

            failure
        },
    );

    assert_eq!(success.unwrap(), 42);
    assert_eq!(failure.unwrap_err(), limited());
    assert_eq!(
        cooldown
            .read("site".into(), false, || async { Ok(7) })
            .await
            .unwrap_err(),
        limited()
    );
}

#[test]
fn reset_times_and_unknown_limits_have_finite_expiry() {
    assert_eq!(super::reset_delay(&limited(), 100), Duration::from_secs(60));

    let known = PrFailure {
        reset_at: Some("1970-01-01T00:02:00Z".into()),
        ..limited()
    };

    assert_eq!(super::reset_delay(&known, 100), Duration::from_secs(20));
    assert_eq!(super::reset_delay(&known, 120), Duration::ZERO);
    assert_eq!(super::reset_delay(&known, 121), Duration::ZERO);
}
