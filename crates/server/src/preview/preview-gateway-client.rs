use std::time::Duration;

use hyper_util::client::legacy::Client;
use hyper_util::client::legacy::connect::HttpConnector;
use hyper_util::rt::{TokioExecutor, TokioTimer};

use crate::preview::gateway_body::Limited;

/* below the 5 s a Node dev server keeps an idle socket */
const POOL_IDLE: Duration = Duration::from_secs(4);
const POOL_PER_HOST: usize = 8;

pub type UpstreamClient = Client<HttpConnector, Limited>;

/* one per slot: its own pool, dialling only the addresses the gateway builds */
pub fn upstream_client(connect: Duration) -> UpstreamClient {
    let mut connector = HttpConnector::new();

    connector.set_connect_timeout(Some(connect));
    connector.set_nodelay(true);
    connector.enforce_http(true);

    Client::builder(TokioExecutor::new())
        .pool_timer(TokioTimer::new())
        .pool_idle_timeout(POOL_IDLE)
        .pool_max_idle_per_host(POOL_PER_HOST)
        .build(connector)
}
