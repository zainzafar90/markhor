use std::time::Duration;

use tokio::sync::oneshot;

use super::*;

const LIMIT: Duration = Duration::from_millis(60);

#[tokio::test]
async fn a_decision_waiting_behind_a_slow_job_is_not_timed_out_unclaimed() {
    let settlement = Arc::new(Settlement::default());
    let (ack, acked) = oneshot::channel();
    let waiting = {
        let settlement = settlement.clone();

        tokio::spawn(async move { settlement.delivered_within_for(LIMIT, acked).await })
    };

    tokio::time::sleep(LIMIT * 4).await;

    assert!(!waiting.is_finished(), "expired while still queued");
    assert!(settlement.claim());

    let _ = ack.send(());

    assert!(waiting.await.unwrap());
}

#[tokio::test]
async fn a_claimed_decision_the_agent_never_takes_is_held_not_expired() {
    let settlement = Arc::new(Settlement::default());
    let (_ack, acked) = oneshot::channel();

    assert!(settlement.claim());
    assert!(settlement.delivered_within_for(LIMIT, acked).await);
}

#[tokio::test]
async fn a_dropped_job_expires_the_decision() {
    let settlement = Settlement::default();
    let (ack, acked) = oneshot::channel::<()>();

    drop(ack);

    assert!(!settlement.delivered_within_for(LIMIT, acked).await);
}
