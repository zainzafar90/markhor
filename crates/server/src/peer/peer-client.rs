use std::time::Duration;

use axum::body::Body;
use axum::http::{Request, Response};
use hyper::body::Incoming;
use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::TokioExecutor;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
const POOL_IDLE: Duration = Duration::from_secs(30);

/* unreachable: nothing sent; no_reply: outcome unknown */
#[derive(Debug)]
pub enum PeerFailure {
    Unreachable(String),
    NoReply(String),
}

/* pooled HTTP/1 over the tailnet; never follows redirects */
#[derive(Clone)]
pub struct PeerClient {
    client: Client<HttpConnector, Body>,
}

impl PeerClient {
    pub fn new() -> Self {
        let mut connector = HttpConnector::new();

        connector.set_connect_timeout(Some(CONNECT_TIMEOUT));
        connector.enforce_http(true);

        let client = Client::builder(TokioExecutor::new())
            .pool_idle_timeout(POOL_IDLE)
            .build(connector);

        Self { client }
    }

    /* deadline covers connect and response headers only */
    pub async fn send(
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
