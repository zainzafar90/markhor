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
async fn inconclusive_probes_preserve_the_scope_cooldown() {
    for class in [PrFailureClass::GhTimeout, PrFailureClass::GhUnreachable] {
        let cooldown = Cooldown::default();
        let calls = AtomicUsize::new(0);
        let unavailable = PrFailure {
            class,
            reset_at: None,
        };

        cooldown
            .read("site".into(), false, || async { Err::<u32, _>(limited()) })
            .await
            .unwrap_err();

        assert_eq!(
            cooldown
                .read("site".into(), true, || async {
                    Err::<u32, _>(unavailable.clone())
                })
                .await
                .unwrap_err(),
            unavailable
        );
        assert_eq!(
            cooldown
                .read("site".into(), false, || async {
                    calls.fetch_add(1, Ordering::SeqCst);

                    Ok(42)
                })
                .await
                .unwrap_err(),
            limited()
        );
        assert_eq!(calls.load(Ordering::SeqCst), 0);
    }
}

#[tokio::test]
async fn queued_forced_waiters_do_not_repeat_an_inconclusive_probe() {
    let cooldown = Cooldown::default();
    let calls = AtomicUsize::new(0);

    cooldown
        .read("site".into(), false, || async { Err::<u32, _>(limited()) })
        .await
        .unwrap_err();

    let probe = || async {
        calls.fetch_add(1, Ordering::SeqCst);
        tokio::time::sleep(Duration::from_millis(20)).await;

        Err::<u32, _>(PrFailure {
            class: PrFailureClass::GhTimeout,
            reset_at: None,
        })
    };
    let (first, second) = tokio::join!(
        cooldown.read("site".into(), true, probe),
        cooldown.read("site".into(), true, probe),
    );

    assert_eq!(first.unwrap_err().class, PrFailureClass::GhTimeout);
    assert_eq!(second.unwrap_err(), limited());
    assert_eq!(calls.load(Ordering::SeqCst), 1);
}
