use std::future::Future;

use tokio::sync::watch;

use crate::wire::wire_result::ApiResult;
use crate::wire::wire_retry::{RetryOutcome, retry_while};

/* None when stopped first */
pub(crate) async fn until_stopped<T>(
    stop: &watch::Sender<bool>,
    work: impl Future<Output = T>,
) -> Option<T> {
    let mut stopped = stop.subscribe();

    tokio::select! {
        biased;
        Ok(_) = stopped.wait_for(|raised| *raised) => None,
        done = work => Some(done),
    }
}

/* a stop seen before a try sends nothing */
pub(crate) async fn retry_until_stopped<T, S, SFut, W, WFut>(
    stop: &watch::Sender<bool>,
    mut send: S,
    wait: W,
) -> Option<RetryOutcome<T>>
where
    S: FnMut() -> SFut,
    SFut: Future<Output = ApiResult<T>>,
    W: FnMut(u64) -> WFut,
    WFut: Future<Output = ()>,
{
    let retrying = retry_while(|| (!*stop.borrow()).then_some(()), |()| send(), wait);

    until_stopped(stop, retrying).await.flatten()
}
