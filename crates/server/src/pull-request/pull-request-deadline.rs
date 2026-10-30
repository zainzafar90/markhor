use std::future::Future;
use std::time::Duration;

use markhor_contract::pull_request_facts::PrFailure;

pub async fn within<T>(
    read: impl Future<Output = Result<T, PrFailure>>,
    budget: Duration,
) -> Result<T, PrFailure> {
    tokio::time::timeout(budget, read)
        .await
        .unwrap_or_else(|_| {
            Err(crate::pull_request::failure::failure(
                markhor_contract::pull_request_facts::PrFailureClass::GhTimeout,
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use markhor_contract::pull_request_facts::PrFailureClass;

    #[tokio::test]
    async fn the_whole_read_times_out_even_while_waiting_on_a_cache_slot() {
        let read = within(
            futures::future::pending::<Result<(), PrFailure>>(),
            Duration::ZERO,
        );
        let result = tokio::time::timeout(Duration::from_millis(100), read).await;

        assert!(matches!(
            result,
            Ok(Err(PrFailure {
                class: PrFailureClass::GhTimeout,
                ..
            }))
        ));
    }
}
