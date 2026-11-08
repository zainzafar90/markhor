/* ported from T3 Code (MIT): packages/provider-core/src/server/maintenanceResolver.ts */
use std::time::Duration;

use markhor_contract::agent_version::AgentVersion;
use reqwest::header::ACCEPT;
use serde::Deserialize;

use crate::update::download::{client, read_capped};

const LOOKUP_LIMIT: Duration = Duration::from_secs(4);
const REPLY_CAP: u64 = 1024 * 1024;

#[derive(Deserialize)]
struct Latest {
    version: String,
}

/* a prerelease is never offered as the update */
fn release_of(version: &str) -> Option<AgentVersion> {
    if version.contains('-') {
        return None;
    }

    AgentVersion::find(version)
}

/* None: unknown; never logs the reply */
pub async fn fetch_latest(registry: &str, package: &str) -> Option<AgentVersion> {
    let url = format!(
        "{}/{}/latest",
        registry.trim_end_matches('/'),
        package.replace('/', "%2F")
    );
    let client = client()
        .inspect_err(|error| tracing::warn!(%error, "http client not built"))
        .ok()?;
    let sent = client.get(url).header(ACCEPT, "application/json");
    let response = match sent.timeout(LOOKUP_LIMIT).send().await {
        Ok(response) => response,
        Err(error) => {
            tracing::debug!(
                package,
                timed_out = error.is_timeout(),
                "version lookup failed"
            );

            return None;
        }
    };

    if !response.status().is_success() {
        tracing::debug!(package, status = %response.status(), "version lookup refused");

        return None;
    }

    let body = read_capped(response, REPLY_CAP)
        .await
        .inspect_err(|_| tracing::debug!(package, "version lookup reply too large"))
        .ok()?;
    let latest: Latest = serde_json::from_slice(&body)
        .inspect_err(|_| tracing::debug!(package, "version lookup reply unreadable"))
        .ok()?;

    release_of(&latest.version)
}

#[cfg(test)]
#[path = "agent-cli-latest-fetch-tests.rs"]
mod tests;
