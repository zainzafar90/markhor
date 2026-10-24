use serde_json::{Value, json};

use crate::api::{SessionApi, success_json};
use crate::http::encode_directory;
use crate::launch::is_native_id;

pub const DENIED: &str = "Denied in Zenro";
pub const NO_QUESTIONS: &str = "Zenro can't answer questions yet";

impl SessionApi {
    /* never "always": no persistent rules */
    pub async fn reply_permission(
        &self,
        session: &str,
        permission: &str,
        allow: bool,
    ) -> Result<(), String> {
        if !is_native_id(session, "ses") || !is_native_id(permission, "per") {
            return Err(format!(
                "unsafe permission ids {session:.40} {permission:.40}"
            ));
        }

        let path = self.path(session, &format!("/permission/{permission}/reply"));

        let body = if allow {
            json!({ "decision": "once" })
        } else {
            json!({ "decision": "reject", "message": DENIED })
        };

        let reply = self
            .call("POST", &path, Some(&body))
            .await
            .map_err(|error| error.to_string())?;

        success_json(&reply, "permission reply").map(|_| ())
    }

    /* the bus never replays a missed ask */
    pub async fn list_permissions(&self, session: &str) -> Result<Vec<Value>, String> {
        if !is_native_id(session, "ses") {
            return Err(format!("unsafe session id {session:.40}"));
        }

        let path = self.path(session, "/permission");
        let reply = self
            .call("GET", &path, None)
            .await
            .map_err(|error| error.to_string())?;
        let value = success_json(&reply, "permission list")?;

        value
            .get("data")
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| "OpenCode permission list has no data".to_owned())
    }

    /* v2 questions are forms */
    pub async fn cancel_question(&self, session: &str, form: &str) -> Result<(), String> {
        if !is_native_id(session, "ses") || !is_native_id(form, "") {
            return Err(format!("unsafe question ids {session:.40} {form:.40}"));
        }

        let message = encode_directory(NO_QUESTIONS);
        let path = self.path(session, &format!("/form/{form}?message={message}"));

        let reply = self
            .call("DELETE", &path, None)
            .await
            .map_err(|error| error.to_string())?;

        success_json(&reply, "question cancel").map(|_| ())
    }
}
