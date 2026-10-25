use std::future::Future;
use std::time::Duration;

use axum::http::{Request, StatusCode};

/* a timeout is unknown, retried like busy */
pub const SEND_TIMEOUT: Duration = Duration::from_secs(10);
const BACKOFF: [Duration; 3] = [
    Duration::from_secs(2),
    Duration::from_secs(8),
    Duration::from_secs(30),
];
const MAX_RETRY_AFTER: Duration = Duration::from_secs(60);

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Outcome {
    Delivered,
    /* 404/410: the browser unsubscribed */
    Gone,
    Transient { retry_after: Option<Duration> },
    Rejected(u16),
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Delivery {
    Delivered,
    Gone,
    GaveUp(String),
    Cancelled,
}

pub fn classify(status: StatusCode, retry_after: Option<Duration>) -> Outcome {
    if status.is_success() {
        return Outcome::Delivered;
    }

    if status == StatusCode::NOT_FOUND || status == StatusCode::GONE {
        return Outcome::Gone;
    }

    if status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
        return Outcome::Transient { retry_after };
    }

    Outcome::Rejected(status.as_u16())
}

/* None: no attempts left */
pub fn retry_delay(failed_attempts: usize, retry_after: Option<Duration>) -> Option<Duration> {
    let backoff = *BACKOFF.get(failed_attempts.checked_sub(1)?)?;

    Some(retry_after.map_or(backoff, |asked| asked.clamp(backoff, MAX_RETRY_AFTER)))
}

/* retry is safe: Topic and tag collapse duplicates */
pub async fn deliver<B, A, F>(client: &reqwest::Client, build: B, allowed: A) -> Delivery
where
    B: Fn() -> Result<Request<Vec<u8>>, String>,
    A: Fn() -> F,
    F: Future<Output = Result<bool, String>>,
{
    deliver_attempts(build, allowed, |request| send(client, request)).await
}

async fn deliver_attempts<B, A, F, S, R>(build: B, allowed: A, send: S) -> Delivery
where
    B: Fn() -> Result<Request<Vec<u8>>, String>,
    A: Fn() -> F,
    F: Future<Output = Result<bool, String>>,
    S: Fn(reqwest::Request) -> R,
    R: Future<Output = Outcome>,
{
    let mut failed = 0;

    loop {
        match allowed().await {
            Ok(true) => {}
            Ok(false) => return Delivery::Cancelled,
            Err(error) => return Delivery::GaveUp(error),
        }

        let request = match build().and_then(to_reqwest) {
            Ok(request) => request,
            Err(error) => return Delivery::GaveUp(error),
        };
        let retry_after = match send(request).await {
            Outcome::Delivered => return Delivery::Delivered,
            Outcome::Gone => return Delivery::Gone,
            Outcome::Rejected(status) => {
                return Delivery::GaveUp(format!("push service rejected it ({status})"));
            }
            Outcome::Transient { retry_after } => retry_after,
        };

        failed += 1;

        let Some(delay) = retry_delay(failed, retry_after) else {
            return Delivery::GaveUp(format!("push service unreachable after {failed} attempts"));
        };

        tokio::time::sleep(delay).await;
    }
}

async fn send(client: &reqwest::Client, request: reqwest::Request) -> Outcome {
    match client.execute(request).await {
        Ok(response) => classify(response.status(), retry_after(&response)),
        Err(error) => {
            tracing::info!(timeout = error.is_timeout(), "push send failed; will retry");

            Outcome::Transient { retry_after: None }
        }
    }
}

fn to_reqwest(request: Request<Vec<u8>>) -> Result<reqwest::Request, String> {
    reqwest::Request::try_from(request).map_err(|error| format!("bad push request: {error}"))
}

fn retry_after(response: &reqwest::Response) -> Option<Duration> {
    let seconds = response.headers().get("retry-after")?.to_str().ok()?;

    seconds.trim().parse().ok().map(Duration::from_secs)
}

#[cfg(test)]
#[path = "push-delivery-tests.rs"]
mod tests;
