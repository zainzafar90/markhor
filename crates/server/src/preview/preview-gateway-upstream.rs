use std::io::ErrorKind;
use std::sync::Arc;

use axum::body::Body;
use axum::http::Uri;
use hyper::body::Incoming;
use hyper::{Request, Response};

use crate::preview::gateway_body::{Limited, is_limit_error};
use crate::preview::gateway_client::UpstreamError;
use crate::preview::gateway_pages as pages;
use crate::preview::slot::SlotShared;

/* the request never names the upstream */
pub fn upstream_uri(shared: &SlotShared, target: &str) -> Result<Uri, String> {
    Uri::builder()
        .scheme("http")
        .authority(shared.upstream.to_string())
        .path_and_query(target)
        .build()
        .map_err(|error| format!("bad upstream address: {error}"))
}

fn refused(error: &std::io::Error) -> bool {
    error.kind() == ErrorKind::ConnectionRefused
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Failure {
    TooLarge,
    Stopped,
    Slow,
    Unavailable,
}

impl Failure {
    pub fn page(self) -> Response<Body> {
        match self {
            Self::TooLarge => pages::too_large(),
            Self::Stopped => pages::stopped(),
            Self::Slow => pages::slow(),
            Self::Unavailable => pages::unavailable(),
        }
    }
}

pub async fn send(
    shared: &Arc<SlotShared>,
    request: Request<Limited>,
) -> Result<Response<Incoming>, Failure> {
    match shared
        .client
        .request(shared.upstream, &shared.check, request)
        .await
    {
        Ok(response) => Ok(response),
        Err(UpstreamError::Request(error)) if is_limit_error(&error) => Err(Failure::TooLarge),
        Err(UpstreamError::Connect(error)) if refused(&error) => {
            shared.mark_stopped();
            tracing::info!(
                slot = shared.index,
                port = shared.gateway_port,
                "preview upstream refused"
            );

            Err(Failure::Stopped)
        }
        Err(UpstreamError::Lost) => {
            shared.mark_stopped();
            tracing::info!(
                slot = shared.index,
                "preview upstream process lost its port"
            );

            Err(Failure::Stopped)
        }
        Err(error @ (UpstreamError::Connect(_) | UpstreamError::TimedOut)) => {
            tracing::warn!(
                slot = shared.index,
                ?error,
                "cannot reach the preview upstream"
            );

            Err(Failure::Slow)
        }
        Err(error) => {
            tracing::warn!(
                slot = shared.index,
                ?error,
                "preview upstream request failed"
            );

            Err(Failure::Unavailable)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::preview::listener_check::{ListenerCheck, system_reader};
    use crate::preview::slot::Limits;

    #[test]
    fn the_upstream_address_comes_from_the_slot_whatever_the_target_says() {
        let v4 = SlotShared::new(
            0,
            41000,
            "127.0.0.1:5173".parse().unwrap(),
            Limits::default(),
            ListenerCheck::new(0, String::new(), system_reader),
        );
        let v6 = SlotShared::new(
            1,
            41001,
            "[::1]:5174".parse().unwrap(),
            Limits::default(),
            ListenerCheck::new(0, String::new(), system_reader),
        );

        assert_eq!(
            upstream_uri(&v4, "/a?b=1").unwrap().to_string(),
            "http://127.0.0.1:5173/a?b=1"
        );
        assert_eq!(
            upstream_uri(&v6, "/").unwrap().to_string(),
            "http://[::1]:5174/"
        );
        let sneaky = upstream_uri(&v4, "//169.254.169.254/x").unwrap();

        assert_eq!(
            sneaky.authority().map(|each| each.as_str()),
            Some("127.0.0.1:5173")
        );
        assert_eq!(sneaky.path(), "//169.254.169.254/x");
    }
}
