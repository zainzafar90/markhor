use std::sync::Arc;

use reqwest::Response;

use crate::stream::stream_source::{ChunkBody, Opened, StreamSource};
use crate::wire::wire_http::network_reason;
use crate::wire::wire_transport::Transport;

pub struct HttpSource {
    transport: Arc<Transport>,
}

pub struct HttpBody(Response);

impl HttpSource {
    pub fn new(transport: Arc<Transport>) -> Self {
        Self { transport }
    }
}

impl ChunkBody for HttpBody {
    async fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, String> {
        let chunk = self.0.chunk().await.map_err(network_reason)?;

        Ok(chunk.map(|bytes| bytes.to_vec()))
    }
}

impl StreamSource for HttpSource {
    type Body = HttpBody;

    async fn open(
        &mut self,
        after: &str,
        last_event_id: Option<&str>,
    ) -> Result<Opened<HttpBody>, String> {
        let Transport::Http(http) = &*self.transport else {
            return Err("this transport has no event stream".to_owned());
        };
        let response = http.open_events(after, last_event_id).await?;
        let status = response.status();

        if status.as_u16() == 401 {
            return Ok(Opened::Unauthorized);
        }

        if !status.is_success() {
            return Ok(Opened::Refused(status.as_u16()));
        }

        Ok(Opened::Body(HttpBody(response)))
    }
}
