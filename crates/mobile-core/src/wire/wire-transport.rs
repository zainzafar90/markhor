use serde::Serialize;
use serde::de::DeserializeOwned;

use crate::demo::demo_server::DemoServer;
use crate::wire::wire_http::HttpTransport;
use crate::wire::wire_request::{Reply, Request};
use crate::wire::wire_result::{ApiResult, Failure, decode_reply};

pub enum Transport {
    Demo(Box<DemoServer>),
    Http(HttpTransport),
    #[cfg(test)]
    Stub(crate::wire::wire_stub::Stub),
}

impl Transport {
    pub async fn send(&self, request: &Request) -> Result<Reply, String> {
        match self {
            Self::Demo(server) => Ok(server.handle(request)),
            Self::Http(http) => http.send(request).await,
            #[cfg(test)]
            Self::Stub(stub) => stub.send(request),
        }
    }
}

impl Transport {
    /* demo has no files; HTTP streams them */
    pub async fn fetch(
        &self,
        path: &str,
        cap: u64,
        sink: &mut (dyn FnMut(&[u8]) -> Result<(), String> + Send),
    ) -> Result<u16, String> {
        match self {
            Self::Demo(_) => Err("no files in the demo".to_owned()),
            Self::Http(http) => http.fetch(path, cap, sink).await,
            #[cfg(test)]
            Self::Stub(_) => Err("no files in the stub".to_owned()),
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
