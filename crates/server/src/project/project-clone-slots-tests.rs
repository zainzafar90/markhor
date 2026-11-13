#![allow(clippy::unwrap_used)]

use std::time::Duration;

use super::*;

fn refused(result: Result<CloneSlot, OpError>) -> bool {
    matches!(result, Err(error) if error.code() == ErrorCode::RateLimited)
}

#[tokio::test]
async fn admits_a_few_clones_then_refuses_until_one_ends() {
    let slots = CloneSlots::default();
    let mut held: Vec<CloneSlot> = (0..MAX_CLONES).map(|_| slots.admit().unwrap()).collect();

    assert!(refused(slots.admit()), "over the cap");

    held.pop();

    assert!(slots.admit().is_ok(), "a freed slot is reused");
}

struct Cleanup(Arc<std::sync::atomic::AtomicBool>);

impl Drop for Cleanup {
    fn drop(&mut self) {
        self.0.store(true, std::sync::atomic::Ordering::SeqCst);
    }
}

#[tokio::test]
async fn stop_cancels_running_clones_waits_for_cleanup_and_refuses_new_ones() {
    let slots = CloneSlots::default();
    let cleaned = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let guard = Cleanup(cleaned.clone());
    let slot = slots.admit().unwrap();
    let running = tokio::spawn(slot.run(async move {
        let _guard = guard;

        std::future::pending::<Result<(), OpError>>().await
    }));

    tokio::time::timeout(Duration::from_secs(5), slots.stop())
        .await
        .expect("stop waits only for the cancelled clone");

    assert!(cleaned.load(std::sync::atomic::Ordering::SeqCst));
    let ended = running.await.unwrap();

    assert!(matches!(ended, Err(error) if error.code() == ErrorCode::RateLimited));
    assert!(refused(slots.admit()), "no clone starts after stop");
}
