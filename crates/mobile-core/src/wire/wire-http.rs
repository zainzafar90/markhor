use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, Response};

use crate::ffi::ffi_error::CoreError;
use crate::wire::wire_redact::without_secrets;
use crate::wire::wire_request::{Method, Reply, Request};

pub const REQUEST_TIMEOUT: Duration = Duration::from_secs(15);
pub const UPLOAD_TIMEOUT: Duration = Duration::from_secs(60);
/* server clone budget 600 s, plus margin */
pub const CLONE_TIMEOUT: Duration = Duration::from_secs(660);

pub fn timeout_for(path: &str) -> Duration {
    if path == crate::wire::wire_api_projects::CLONE_PATH {
        return CLONE_TIMEOUT;
    }

    REQUEST_TIMEOUT
}
const ACCEPT_JSON: &str = "application/json; markhor-worktrees=1; markhor-summary=1";
const ACCEPT_STREAM: &str =
    "text/event-stream; markhor-worktrees=1; markhor-clone-progress=1; markhor-background-tasks=1";
const MAX_BODY_BYTES: usize = 8 * 1024 * 1024;

pub struct HttpTransport {
    pub(crate) client: Client,
    pub(crate) origin: String,
    pub(crate) token: String,
}

pub fn build_client(user_agent: &str) -> Result<Client, CoreError> {
    Client::builder()
        .user_agent(user_agent)
        .redirect(Policy::none())
        .build()
        .map_err(|error| CoreError::internal(format!("http client: {error}")))
}

pub fn network_reason(error: reqwest::Error) -> String {
    if error.is_timeout() {
        return "request timed out".to_owned();
    }

    format!(
        "network error: {}",
        without_secrets(&error.without_url().to_string())
    )
}

fn retry_after_ms(response: &Response) -> Option<u64> {
    let seconds: f64 = response
        .headers()
        .get("retry-after")?
        .to_str()
        .ok()?
        .parse()
        .ok()?;

    (seconds.is_finite() && seconds >= 0.0).then_some((seconds * 1_000.0) as u64)
}

async fn read_capped(mut response: Response) -> Result<String, String> {
    let mut bytes = Vec::new();

    while let Some(chunk) = response.chunk().await.map_err(network_reason)? {
        if bytes.len() + chunk.len() > MAX_BODY_BYTES {
            return Err("reply too large".to_owned());
        }

        bytes.extend_from_slice(&chunk);
    }

    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

impl HttpTransport {
    pub fn new(client: Client, origin: String, token: String) -> Self {
        Self {
            client,
            origin,
            token,
        }
    }

    pub async fn send(&self, request: &Request) -> Result<Reply, String> {
        let url = format!("{}{}", self.origin, request.path);
        let builder = match request.method {
            Method::Get => self.client.get(url),
            Method::Post => self.client.post(url),
            Method::Put => self.client.put(url),
        };
        let mut builder = builder
            .bearer_auth(&self.token)
            .header("Accept", ACCEPT_JSON)
            .timeout(timeout_for(&request.path));

        if let Some(body) = &request.body {
            builder = builder
                .header("Content-Type", "application/json")
                .body(body.clone());
        }

        if let Some(raw) = &request.raw {
            builder = builder
                .header("Content-Type", "application/octet-stream")
                .timeout(UPLOAD_TIMEOUT)
                .body(raw.clone());
        }

        let response = builder.send().await.map_err(network_reason)?;
        let status = response.status().as_u16();
        let retry_after_ms = retry_after_ms(&response);

        /* 401 is decided before reading the body */
        if status == 401 {
            return Ok(Reply {
                status,
                body: String::new(),
                retry_after_ms: None,
            });
        }

        let body = read_capped(response).await?;

        Ok(Reply {
            status,
            body,
            retry_after_ms,
        })
    }

    pub async fn open_events(
        &self,
        after: &str,
        last_event_id: Option<&str>,
    ) -> Result<Response, String> {
        let query = crate::wire::wire_routes::query_string(&[("after", Some(after.to_owned()))]);
        let mut builder = self
            .client
            .get(format!("{}/v1/events{query}", self.origin))
            .bearer_auth(&self.token)
            .header("Accept", ACCEPT_STREAM);

        if let Some(id) = last_event_id {
            builder = builder.header("Last-Event-ID", id);
        }

        builder.send().await.map_err(network_reason)
    }
}

#[cfg(test)]
#[path = "wire-http-tests.rs"]
mod tests;
