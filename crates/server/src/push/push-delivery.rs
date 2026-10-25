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
pub async fn deliver<B>(client: &reqwest::Client, build: B) -> Delivery
where
    B: Fn() -> Result<Request<Vec<u8>>, String>,
{
    let mut failed = 0;

    loop {
        let request = match build().and_then(to_reqwest) {
            Ok(request) => request,
            Err(error) => return Delivery::GaveUp(error),
        };
        let retry_after = match send(client, request).await {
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
mod tests {
    use super::*;

    #[test]
    fn success_gone_busy_and_bad_requests_are_told_apart() {
        let wait = Some(Duration::from_secs(5));

        assert_eq!(classify(StatusCode::CREATED, None), Outcome::Delivered);
        assert_eq!(classify(StatusCode::GONE, None), Outcome::Gone);
        assert_eq!(classify(StatusCode::NOT_FOUND, None), Outcome::Gone);
        assert_eq!(
            classify(StatusCode::TOO_MANY_REQUESTS, wait),
            Outcome::Transient { retry_after: wait }
        );
        assert_eq!(
            classify(StatusCode::BAD_GATEWAY, None),
            Outcome::Transient { retry_after: None }
        );
        assert_eq!(
            classify(StatusCode::FORBIDDEN, None),
            Outcome::Rejected(403)
        );
        assert_eq!(
            classify(StatusCode::PAYLOAD_TOO_LARGE, None),
            Outcome::Rejected(413)
        );
    }

    #[test]
    fn retries_back_off_three_times_then_stop_and_retry_after_is_capped() {
        assert_eq!(retry_delay(1, None), Some(Duration::from_secs(2)));
        assert_eq!(retry_delay(3, None), Some(Duration::from_secs(30)));
        assert_eq!(retry_delay(4, None), None);
        assert_eq!(retry_delay(0, None), None);
        assert_eq!(
            retry_delay(1, Some(Duration::from_secs(600))),
            Some(MAX_RETRY_AFTER)
        );
        assert_eq!(
            retry_delay(2, Some(Duration::from_secs(1))),
            Some(Duration::from_secs(8))
        );
    }
}
