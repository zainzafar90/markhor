use super::*;

#[tokio::test]
async fn revocation_during_backoff_prevents_the_next_push_attempt() {
    let revoked = std::cell::Cell::new(false);
    let attempts = std::cell::Cell::new(0);
    let delivery = deliver_attempts(
        || {
            Request::post("https://push.test/endpoint")
                .body(Vec::new())
                .map_err(|error| error.to_string())
        },
        || std::future::ready(Ok(!revoked.get())),
        |_| {
            attempts.set(attempts.get() + 1);
            revoked.set(true);

            std::future::ready(Outcome::Transient { retry_after: None })
        },
    )
    .await;

    assert_eq!(delivery, Delivery::Cancelled);
    assert_eq!(attempts.get(), 1);
}

#[tokio::test]
async fn revoked_queued_pushes_are_cancelled_before_building_or_sending() {
    let delivery = deliver_attempts(
        || panic!("revoked device reached push encryption"),
        || std::future::ready(Ok(false)),
        |_| std::future::ready(Outcome::Delivered),
    )
    .await;

    assert_eq!(delivery, Delivery::Cancelled);
}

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
