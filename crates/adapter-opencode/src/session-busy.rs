use std::time::Duration;

use serde_json::Value;
use tokio::time::{Instant, sleep};

use crate::api::{SessionApi, success_json};

const SETTLE_LIMIT: Duration = Duration::from_secs(3);
const SETTLE_POLL: Duration = Duration::from_millis(250);
const ACTIVE_PATH: &str = "/api/session/active";

pub const STILL_STOPPING: &str =
    "OpenCode is still stopping this chat's previous run. Send the message again in a moment.";

impl SessionApi {
    /* listed and not idle means running */
    async fn running(&self) -> Result<bool, String> {
        let reply = self
            .call("GET", ACTIVE_PATH, None)
            .await
            .map_err(|error| format!("could not check whether OpenCode is busy: {error}"))?;

        if reply.status == 404 {
            tracing::warn!("opencode has no {ACTIVE_PATH}; assuming the session is idle");

            return Ok(false);
        }

        let value = success_json(&reply, "busy check")?;
        let active = value.get("data").unwrap_or(&value);

        Ok(active
            .get(&self.session)
            .is_some_and(|state| state.get("type").and_then(Value::as_str) != Some("idle")))
    }
}

/* Ok(true): an earlier run was stopped */
pub async fn settle_busy(api: &SessionApi) -> Result<bool, String> {
    if !api.running().await? {
        return Ok(false);
    }

    tracing::warn!(session = %api.session, "opencode session busy at turn start; stopping it");

    if let Err(error) = api.interrupt().await {
        tracing::warn!(%error, "could not interrupt the busy opencode session");
    }

    let deadline = Instant::now() + SETTLE_LIMIT;

    while Instant::now() < deadline {
        sleep(SETTLE_POLL).await;

        if !api.running().await? {
            return Ok(true);
        }
    }

    Err(STILL_STOPPING.to_owned())
}
