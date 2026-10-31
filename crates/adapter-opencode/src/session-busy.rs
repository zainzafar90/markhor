use serde_json::{Map, Value};

use crate::session_api::{SessionApi, success_json};

const ACTIVE_PATH: &str = "/api/session/active";

impl SessionApi {
    /* listed and not idle means running */
    async fn running(&self) -> Result<bool, String> {
        self.session_running(&self.session).await
    }

    pub(crate) async fn session_running(&self, session: &str) -> Result<bool, String> {
        let active = self.active_sessions().await?;

        Ok(active.get(session).is_some_and(not_idle))
    }

    /* busy sessions we do not know: a child the stop never saw, or someone else's */
    pub(crate) async fn busy_beyond(&self, known: &[String]) -> Result<Vec<String>, String> {
        let active = self.active_sessions().await?;

        Ok(active
            .iter()
            .filter(|(id, state)| not_idle(state) && !known.contains(id))
            .map(|(id, _)| id.clone())
            .collect())
    }

    /* any other shape proves nothing about who is idle */
    async fn active_sessions(&self) -> Result<Map<String, Value>, String> {
        let reply = self
            .call("GET", ACTIVE_PATH, None)
            .await
            .map_err(|error| format!("could not check whether OpenCode is busy: {error}"))?;

        let value = success_json(&reply, "busy check")?;

        value
            .get("data")
            .and_then(Value::as_object)
            .cloned()
            .ok_or_else(|| "OpenCode activity is not a session map".to_owned())
    }
}

fn not_idle(state: &Value) -> bool {
    state.get("type").and_then(Value::as_str) != Some("idle")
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
