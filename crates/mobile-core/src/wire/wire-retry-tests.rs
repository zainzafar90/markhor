use std::cell::{Cell, RefCell};

use zenro_contract::reply::ErrorReply;

use super::*;

fn rejected(status: u16, code: ErrorCode, retry_after_ms: Option<u64>) -> Failure {
    Failure::Rejected {
        status,
        error: ErrorReply {
            environment_id: None,
            error: code,
            message: "m".into(),
            detail: None,
            reset_at: None,
        },
        retry_after_ms,
    }
}

async fn run(results: Vec<ApiResult<u8>>) -> (RetryOutcome<u8>, Vec<u64>, u32) {
    let queue = RefCell::new(results.into_iter());
    let calls = Cell::new(0);
    let waits = RefCell::new(Vec::new());
    let outcome = retry_idempotent(
        || {
            calls.set(calls.get() + 1);
            let next = queue.borrow_mut().next();

            async move { next.unwrap_or(Err(Failure::unknown("empty"))) }
        },
        |ms| {
            waits.borrow_mut().push(ms);
            async {}
        },
    )
    .await;

    (outcome, waits.into_inner(), calls.get())
}

#[tokio::test]
async fn returns_the_first_success_without_waiting() {
    let (outcome, waits, calls) = run(vec![Ok(7)]).await;

    assert_eq!(outcome, RetryOutcome::Ok(7));
    assert!(waits.is_empty());
    assert_eq!(calls, 1);
}

#[tokio::test]
async fn retries_unknown_outcomes_with_backoff_then_succeeds() {
    let (outcome, waits, _) = run(vec![
        Err(Failure::unknown("timeout")),
        Err(Failure::unknown("timeout")),
        Ok(1),
    ])
    .await;

    assert_eq!(outcome, RetryOutcome::Ok(1));
    assert_eq!(waits, [1_000, 2_000]);
}

#[tokio::test]
async fn honours_retry_after_for_rate_limits_and_persistence_failures() {
    let (outcome, waits, _) = run(vec![
        Err(rejected(429, ErrorCode::RateLimited, Some(5_000))),
        Err(rejected(503, ErrorCode::PersistenceFailed, None)),
        Ok(2),
    ])
    .await;

    assert_eq!(outcome, RetryOutcome::Ok(2));
    assert_eq!(waits, [5_000, 2_000]);
}

#[tokio::test]
async fn a_401_stops_at_once_as_unauthorized() {
    let (outcome, waits, calls) =
        run(vec![Err(rejected(401, ErrorCode::Unauthorized, None))]).await;

    assert_eq!(outcome, RetryOutcome::Unauthorized);
    assert!(waits.is_empty());
    assert_eq!(calls, 1);
}

#[tokio::test]
async fn a_definite_rejection_is_not_retried() {
    let conflict = rejected(409, ErrorCode::CommandIdConflict, None);
    let (outcome, _, calls) = run(vec![Err(conflict.clone())]).await;

    assert_eq!(outcome, RetryOutcome::Failed(conflict));
    assert_eq!(calls, 1);
}

#[tokio::test]
async fn gives_up_after_eight_attempts_with_the_last_failure() {
    let failures = (0..10).map(|_| Err(Failure::unknown("down"))).collect();
    let (outcome, waits, calls) = run(failures).await;

    assert_eq!(outcome, RetryOutcome::Exhausted(Failure::unknown("down")));
    assert_eq!(calls, 8);
    assert_eq!(waits.len(), 8);
}
