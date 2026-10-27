use std::future::Future;
use std::time::{Duration, Instant};

const POLL: Duration = Duration::from_millis(20);

/* polls until the condition holds; panics with `message` past the deadline */
pub async fn until(deadline: Duration, message: &str, mut done: impl FnMut() -> bool) {
    until_async(deadline, message, || std::future::ready(done())).await;
}

pub async fn until_async<F, Fut>(deadline: Duration, message: &str, mut done: F)
where
    F: FnMut() -> Fut,
    Fut: Future<Output = bool>,
{
    let end = Instant::now() + deadline;

    while !done().await {
        assert!(Instant::now() < end, "{message}");
        tokio::time::sleep(POLL).await;
    }
}
