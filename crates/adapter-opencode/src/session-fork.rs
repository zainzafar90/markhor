use serde_json::json;

use crate::session_api::{SessionApi, SessionInfo, session_info, success_json};

impl SessionApi {
    /* a new session copies the history before the message; the old one stays */
    pub async fn fork(&self, before: Option<&str>) -> Result<SessionInfo, String> {
        let body = match before {
            Some(message) => json!({ "before": message }),
            None => json!({}),
        };
        let reply = self
            .call("POST", &self.path(&self.session, "/fork"), Some(&body))
            .await
            .map_err(|error| format!("could not fork the OpenCode session: {error}"))?;

        session_info(&success_json(&reply, "session fork")?)
    }
}
