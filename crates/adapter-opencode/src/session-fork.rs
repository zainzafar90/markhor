/* ported from T3 Code (MIT): packages/provider-opencode/src/server/v2/adapter.ts */
use serde_json::json;

use crate::session_api::{SessionApi, SessionInfo, session_info, success_json};

impl SessionApi {
    /* copies history before the message; old session stays */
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

    /* forks start in the source's directory */
    pub async fn move_to(&self, directory: &str) -> Result<(), String> {
        let body = json!({ "directory": directory });
        let reply = self
            .call("POST", &self.path(&self.session, "/move"), Some(&body))
            .await
            .map_err(|error| format!("could not move the OpenCode session: {error}"))?;

        success_json(&reply, "session move").map(|_| ())
    }
}
