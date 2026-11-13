#![allow(clippy::unwrap_used)]

use std::time::Duration;

use super::*;

fn refused(result: Result<CloneSlot, OpError>) -> bool {
    matches!(result, Err(error) if error.code() == ErrorCode::RateLimited)
}

#[tokio::test]
async fn admits_a_few_clones_then_refuses_until_one_ends() {
    let slots = CloneSlots::default();
    let mut held: Vec<CloneSlot> = (0..MAX_CLONES)
        .map(|_| slots.admit(ProjectId::new_v7()).unwrap())
        .collect();

    assert!(refused(slots.admit(ProjectId::new_v7())), "over the cap");

    held.pop();

    assert!(
        slots.admit(ProjectId::new_v7()).is_ok(),
        "a freed slot is reused"
    );
}

#[tokio::test]
async fn stop_cancels_running_clones_waits_for_cleanup_and_refuses_new_ones() {
    let slots = CloneSlots::default();
    let cleaned = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let marked = cleaned.clone();
    let mut slot = slots.admit(ProjectId::new_v7()).unwrap();
    let running = tokio::spawn(async move {
        let stopped = slot.stopped().await;

        tokio::time::sleep(Duration::from_millis(100)).await;
        marked.store(true, std::sync::atomic::Ordering::SeqCst);
        drop(slot);

        Err::<(), OpError>(stopped)
    });

    tokio::time::timeout(Duration::from_secs(5), slots.stop())
        .await
        .expect("stop waits only for the cancelled clone");

    assert!(cleaned.load(std::sync::atomic::Ordering::SeqCst));
    let ended = running.await.unwrap();

    assert!(matches!(ended, Err(error) if error.code() == ErrorCode::RateLimited));
    assert!(
        refused(slots.admit(ProjectId::new_v7())),
        "no clone starts after stop"
    );
}
