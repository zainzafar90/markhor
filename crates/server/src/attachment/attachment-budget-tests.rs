use super::*;

const SHORT: Duration = Duration::from_millis(30);

#[tokio::test]
async fn uploads_past_the_budget_are_refused_after_a_short_wait() {
    let budget = UploadBudget::with_limits(100, SHORT);
    let first = budget.reserve(60).await.unwrap();
    let second = budget.reserve(40).await.unwrap();

    assert_eq!(budget.reserve(1).await.err(), Some(BudgetFull));
    drop((first, second));
}

#[tokio::test]
async fn released_bytes_admit_the_next_upload() {
    let budget = UploadBudget::with_limits(100, SHORT);
    let held = budget.reserve(100).await.unwrap();

    assert!(budget.reserve(10).await.is_err());

    drop(held);

    assert!(budget.reserve(100).await.is_ok());
}

#[tokio::test]
async fn a_waiting_upload_gets_in_when_room_appears_inside_the_wait() {
    let budget = UploadBudget::with_limits(100, Duration::from_secs(5));
    let held = budget.reserve(100).await.unwrap();
    let waiting = tokio::spawn({
        let budget = budget.clone();

        async move { budget.reserve(50).await.is_ok() }
    });

    tokio::time::sleep(SHORT).await;
    drop(held);

    assert!(waiting.await.unwrap());
}

#[tokio::test]
async fn clones_share_one_budget_and_one_oversized_ask_is_capped_to_the_whole() {
    let budget = UploadBudget::with_limits(100, SHORT);
    let whole = budget.reserve(u32::MAX).await.unwrap();

    assert!(budget.clone().reserve(1).await.is_err());
    drop(whole);
    assert!(budget.reserve(1).await.is_ok());
}

#[tokio::test]
async fn a_dropped_waiter_does_not_hold_or_leak_bytes() {
    let budget = UploadBudget::with_limits(100, Duration::from_secs(5));
    let held = budget.reserve(100).await.unwrap();
    let waiter = tokio::spawn({
        let budget = budget.clone();

        async move { budget.reserve(100).await.is_ok() }
    });

    tokio::time::sleep(SHORT).await;
    waiter.abort();
    drop(held);

    assert!(budget.reserve(100).await.is_ok());
}
