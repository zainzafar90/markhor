use std::future::Future;
use std::time::Duration;

use markhor_contract::reply::ErrorCode;
use tokio::sync::watch;

use crate::op_error::OpError;

pub async fn retry_send<F, Fut>(
    shutdown: &watch::Receiver<bool>,
    pause: Duration,
    mut deliver: F,
) -> Result<(), OpError>
where
    F: FnMut() -> Fut,
    Fut: Future<Output = Result<(), OpError>>,
{
    let mut persistence_errors = 0;
    let mut shutdown = shutdown.clone();

    loop {
        match deliver().await {
            Ok(()) => return Ok(()),
            Err(OpError::Rejected {
                code: ErrorCode::GitBusy,
                ..
            }) => {}
            Err(OpError::Persistence(error)) => {
                persistence_errors += 1;

                if persistence_errors >= 3 {
                    return Err(OpError::Persistence(error));
                }
            }
            Err(error) => return Err(error),
        }

        if *shutdown.borrow() {
            return Err(OpError::Persistence(
                "scheduled send remains pending at shutdown".into(),
            ));
        }

        tokio::select! {
            _ = tokio::time::sleep(pause) => {}
            _ = shutdown.changed() => return Err(OpError::Persistence("scheduled send remains pending at shutdown".into())),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn busy_sends_retry_beyond_the_error_budget_then_deliver_once() {
        let (_stop, shutdown) = watch::channel(false);
        let attempts = std::cell::Cell::new(0);
        let result = retry_send(&shutdown, Duration::ZERO, || {
            attempts.set(attempts.get() + 1);
            let result = if attempts.get() <= 5 {
                Err(OpError::rejected(ErrorCode::GitBusy, "folder busy"))
            } else {
                Ok(())
            };

            std::future::ready(result)
        })
        .await;

        assert!(result.is_ok());
        assert_eq!(attempts.get(), 6);
    }
}
