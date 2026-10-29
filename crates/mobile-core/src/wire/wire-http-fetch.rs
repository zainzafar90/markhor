use crate::wire::wire_http::{HttpTransport, REQUEST_TIMEOUT, network_reason};

const FETCH_TIMEOUT: std::time::Duration = std::time::Duration::from_secs(120);

impl HttpTransport {
    /* streams a GET body to the sink; 401 and errors never reach it */
    pub async fn fetch(
        &self,
        path: &str,
        cap: u64,
        sink: &mut (dyn FnMut(&[u8]) -> Result<(), String> + Send),
    ) -> Result<u16, String> {
        let mut response = self
            .client
            .get(format!("{}{path}", self.origin))
            .bearer_auth(&self.token)
            .timeout(FETCH_TIMEOUT.max(REQUEST_TIMEOUT))
            .send()
            .await
            .map_err(network_reason)?;
        let status = response.status().as_u16();
        let mut total = 0u64;

        if !(200..300).contains(&status) {
            return Ok(status);
        }

        while let Some(chunk) = response.chunk().await.map_err(network_reason)? {
            total += chunk.len() as u64;

            if total > cap {
                return Err("file too large".to_owned());
            }

            sink(&chunk)?;
        }

        Ok(status)
    }
}
