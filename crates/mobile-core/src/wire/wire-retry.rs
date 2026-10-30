use std::future::Future;

use crate::wire::wire_backoff::backoff_delay_ms;
use crate::wire::wire_result::{ApiResult, Failure};
use markhor_contract::reply::ErrorCode;

const MAX_ATTEMPTS: u32 = 8;

#[derive(Debug, PartialEq)]
pub enum RetryOutcome<T> {
    Ok(T),
    Unauthorized,
    Failed(Failure),
    Exhausted(Failure),
}

pub fn is_unknown_outcome(failure: &Failure) -> bool {
    match failure {
        Failure::Unknown { .. } => true,
        Failure::Rejected { error, .. } => matches!(
            error.error,
            ErrorCode::PersistenceFailed | ErrorCode::RateLimited
        ),
        Failure::Unauthorized => false,
    }
}

pub async fn retry_idempotent<T, S, SFut, W, WFut>(mut send: S, wait: W) -> RetryOutcome<T>
where
    S: FnMut() -> SFut,
    SFut: Future<Output = ApiResult<T>>,
    W: FnMut(u64) -> WFut,
    WFut: Future<Output = ()>,
{
    retry_while(|| Some(()), |()| send(), wait)
        .await
        .unwrap_or_else(|| RetryOutcome::Exhausted(Failure::unknown("stopped")))
}

/* gate runs before every attempt; None stops without another request */
pub async fn retry_while<C, T, G, S, SFut, W, WFut>(
    mut gate: G,
    mut send: S,
    mut wait: W,
) -> Option<RetryOutcome<T>>
where
    G: FnMut() -> Option<C>,
    S: FnMut(C) -> SFut,
    SFut: Future<Output = ApiResult<T>>,
    W: FnMut(u64) -> WFut,
    WFut: Future<Output = ()>,
{
    let mut last = Failure::unknown("no attempt was made");

    for attempt in 0..MAX_ATTEMPTS {
        let context = gate()?;
        let failure = match send(context).await {
            Ok(value) => return Some(RetryOutcome::Ok(value)),
            Err(failure) => failure,
        };

        if failure.is_unauthorized() {
            return Some(RetryOutcome::Unauthorized);
        }

        if !is_unknown_outcome(&failure) {
            return Some(RetryOutcome::Failed(failure));
        }

        let after = match &failure {
            Failure::Rejected { retry_after_ms, .. } => *retry_after_ms,
            Failure::Unknown { .. } | Failure::Unauthorized => None,
        };

        last = failure;
        wait(after.unwrap_or_else(|| backoff_delay_ms(attempt))).await;
    }

    Some(RetryOutcome::Exhausted(last))
}

#[cfg(test)]
#[path = "wire-retry-tests.rs"]
mod tests;
