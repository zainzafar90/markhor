use std::sync::Arc;
use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, Response};
use hyper::body::Incoming;
use hyper_rustls::{HttpsConnector, HttpsConnectorBuilder};
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioTimer};

use crate::access::rate_limit::Admission;
use crate::access::rate_limit_keyed::KeyedLimiter;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const POOL_IDLE: Duration = Duration::from_secs(30);
const POOL_IDLE_PER_PEER: usize = 8;

/* unreachable: nothing sent; no_reply: outcome unknown */
#[derive(Debug)]
pub enum PeerFailure {
    Unreachable(String),
    NoReply(String),
}

/* pooled HTTP/1 or HTTPS; never follows redirects */
#[derive(Clone)]
pub struct PeerClient {
    client: Client<HttpsConnector<HttpConnector>, Body>,
    limiter: Arc<KeyedLimiter>,
}

impl PeerClient {
    pub fn new() -> Self {
        Self::with_pool_idle(POOL_IDLE)
    }

    fn with_pool_idle(idle: Duration) -> Self {
        let mut connector = HttpConnector::new();

        connector.set_connect_timeout(Some(CONNECT_TIMEOUT));
        connector.enforce_http(false);

        /* without a timer the idle timeout never fires */
        let client = Client::builder(TokioExecutor::new())
            .pool_timer(TokioTimer::new())
            .pool_idle_timeout(idle)
            .pool_max_idle_per_host(POOL_IDLE_PER_PEER)
            .build(
                HttpsConnectorBuilder::new()
                    .with_webpki_roots()
                    .https_or_http()
                    .enable_http1()
                    .wrap_connector(connector),
            );

        Self {
            client,
            limiter: Arc::new(KeyedLimiter::new()),
        }
    }

    pub fn admit(&self, key: &str) -> Admission {
        self.limiter.check(key)
    }

    pub async fn send(
        &self,
        request: Request<Body>,
        deadline: Duration,
    ) -> Result<Response<Body>, PeerFailure> {
        let end = tokio::time::Instant::now() + deadline;
        let reply = self.send_stream(request, deadline).await?;

        Ok(reply.map(|body| crate::peer::body::bounded(Body::new(body), end)))
    }

    /* deadline covers connect and response headers only */
    pub async fn send_stream(
        &self,
        request: Request<Body>,
        deadline: Duration,
    ) -> Result<Response<Incoming>, PeerFailure> {
        match tokio::time::timeout(deadline, self.client.request(request)).await {
            Err(_) => Err(PeerFailure::NoReply(format!(
                "no reply within {}s",
                deadline.as_secs()
            ))),
            Ok(Err(error)) if error.is_connect() => {
                Err(PeerFailure::Unreachable(format!("cannot connect: {error}")))
            }
            Ok(Err(error)) => Err(PeerFailure::NoReply(format!("connection failed: {error}"))),
            Ok(Ok(response)) => Ok(response),
        }
    }
}

impl Default for PeerClient {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
#[path = "peer-client-tests.rs"]
mod tests;
