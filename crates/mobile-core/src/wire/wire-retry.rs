use std::future::Future;

use crate::wire::wire_backoff::backoff_delay_ms;
use crate::wire::wire_result::{ApiResult, Failure};
use zenro_contract::reply::ErrorCode;

const MAX_ATTEMPTS: u32 = 8;

#[derive(Debug, PartialEq)]
pub enum RetryOutcome<T> {
    Ok(T),
    Unauthorized,
    Failed(Failure),
    Exhausted(Failure),
}

/* the server may not have seen the write, or may have */
pub fn is_unknown_outcome(failure: &Failure) -> bool {
    match failure {
        Failure::Unknown { .. } => true,
        Failure::Rejected { error, .. } => matches!(
            error.error,
            ErrorCode::PersistenceFailed | ErrorCode::RateLimited
        ),
    }
}

/* only for writes the server dedupes by id */
pub async fn retry_idempotent<T, S, SFut, W, WFut>(mut send: S, mut wait: W) -> RetryOutcome<T>
where
    S: FnMut() -> SFut,
    SFut: Future<Output = ApiResult<T>>,
    W: FnMut(u64) -> WFut,
    WFut: Future<Output = ()>,
{
    let mut last = Failure::unknown("no attempt was made");

    for attempt in 0..MAX_ATTEMPTS {
        let failure = match send().await {
            Ok(value) => return RetryOutcome::Ok(value),
            Err(failure) => failure,
        };

        if failure.is_unauthorized() {
            return RetryOutcome::Unauthorized;
        }

        if !is_unknown_outcome(&failure) {
            return RetryOutcome::Failed(failure);
        }

        let after = match &failure {
            Failure::Rejected { retry_after_ms, .. } => *retry_after_ms,
            Failure::Unknown { .. } => None,
        };

        last = failure;
        wait(after.unwrap_or_else(|| backoff_delay_ms(attempt))).await;
    }

    RetryOutcome::Exhausted(last)
}

#[cfg(test)]
#[path = "wire-retry-tests.rs"]
mod tests;
