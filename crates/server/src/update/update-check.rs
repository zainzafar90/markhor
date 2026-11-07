use std::time::Duration;

use reqwest::StatusCode;
use reqwest::header::{ACCEPT, USER_AGENT};
use serde::Deserialize;

use crate::update::download::{client, read_capped};
use crate::update::source::{ReleaseSource, user_agent};
use crate::update::version::parse_release;

const CHECK_TIMEOUT: Duration = Duration::from_secs(20);
const MAX_REPLY: u64 = 1024 * 1024;
const BACKOFF: [Duration; 2] = [Duration::from_secs(2), Duration::from_secs(8)];

/* log classes only: never network text */
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CheckError {
    Transient(&'static str),
    Permanent(&'static str),
}

impl CheckError {
    pub fn class(self) -> &'static str {
        match self {
            Self::Transient(class) | Self::Permanent(class) => class,
        }
    }
}

#[derive(Deserialize)]
struct LatestReply {
    tag_name: String,
}

fn classify(status: StatusCode) -> Result<(), CheckError> {
    if status.is_success() {
        return Ok(());
    }

    if status.is_server_error() || status == StatusCode::TOO_MANY_REQUESTS {
        return Err(CheckError::Transient("busy"));
    }

    Err(CheckError::Permanent("refused"))
}

async fn fetch_once(source: &ReleaseSource, current: &str) -> Result<String, CheckError> {
    let client = client().map_err(|_| CheckError::Permanent("client"))?;
    let response = client
        .get(source.latest_url())
        .header(USER_AGENT, user_agent(current))
        .header(ACCEPT, "application/vnd.github+json")
        .timeout(CHECK_TIMEOUT)
        .send()
        .await
        .map_err(|error| match error.is_timeout() {
            true => CheckError::Transient("timed-out"),
            false => CheckError::Transient("network"),
        })?;

    classify(response.status())?;

    let body = read_capped(response, MAX_REPLY)
        .await
        .map_err(|_| CheckError::Transient("reply"))?;
    let reply: LatestReply =
        serde_json::from_slice(&body).map_err(|_| CheckError::Permanent("bad-reply"))?;

    match parse_release(&reply.tag_name) {
        Some(_) => Ok(reply.tag_name),
        None => Err(CheckError::Permanent("unknown-tag")),
    }
}

/* owns the check's retry policy */
pub async fn fetch_latest(source: &ReleaseSource, current: &str) -> Result<String, CheckError> {
    let mut delays = BACKOFF.iter();

    loop {
        match fetch_once(source, current).await {
            Err(CheckError::Transient(class)) => {
                let Some(delay) = delays.next() else {
                    return Err(CheckError::Transient(class));
                };

                tracing::warn!(class, "update check failed; retrying");
                tokio::time::sleep(*delay).await;
            }
            other => return other,
        }
    }
}
