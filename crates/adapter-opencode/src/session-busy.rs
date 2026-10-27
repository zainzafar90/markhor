use serde_json::Value;

use crate::api::{SessionApi, success_json};

const ACTIVE_PATH: &str = "/api/session/active";

impl SessionApi {
    /* listed and not idle means running */
    async fn running(&self) -> Result<bool, String> {
        self.session_running(&self.session).await
    }

    pub(crate) async fn session_running(&self, session: &str) -> Result<bool, String> {
        let reply = self
            .call("GET", ACTIVE_PATH, None)
            .await
            .map_err(|error| format!("could not check whether OpenCode is busy: {error}"))?;

        let value = success_json(&reply, "busy check")?;
        let active = value.get("data").unwrap_or(&value);

        Ok(active
            .get(session)
            .is_some_and(|state| state.get("type").and_then(Value::as_str) != Some("idle")))
    }
}

pub async fn require_idle(api: &SessionApi) -> Result<(), String> {
    if api.running().await? {
        return Err(
            "OpenCode is busy in this session. Wait for its current run to finish before sending again."
                .to_owned(),
        );
    }

    Ok(())
}
