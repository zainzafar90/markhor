use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::demo::demo_server::DemoServer;
use crate::wire::wire_http::HttpTransport;
use crate::wire::wire_request::{Reply, Request};
use crate::wire::wire_result::{ApiResult, Failure, decode_reply};

/* where bytes go: a real server, or the built-in demo */
pub enum Transport {
    Demo(Box<DemoServer>),
    Http(HttpTransport),
}

impl Transport {
    /* Err: no reply at all, so the outcome is unknown */
    pub async fn send(&self, request: &Request) -> Result<Reply, String> {
        match self {
            Self::Demo(server) => Ok(server.handle(request)),
            Self::Http(http) => http.send(request).await,
        }
    }
}

pub async fn call<T: DeserializeOwned>(transport: &Transport, request: Request) -> ApiResult<T> {
    match transport.send(&request).await {
        Ok(reply) => decode_reply(&reply),
        Err(reason) => Err(Failure::unknown(reason)),
    }
}

pub async fn post_json<T: DeserializeOwned, B: Serialize>(
    transport: &Transport,
    path: String,
    body: &B,
) -> ApiResult<T> {
    let text = serde_json::to_string(body)
        .map_err(|_| Failure::unknown("the request could not be encoded"))?;

    call(transport, Request::post(path, text)).await
}
