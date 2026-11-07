use markhor_contract::adapter::ApprovalAnswer;
use serde_json::{Value, json};

use crate::http::encode_directory;
use crate::launch::is_native_id;
use crate::session_api::{SessionApi, success_json};

pub const DENIED: &str = "Denied in Markhor";
pub const NO_QUESTIONS: &str = "Markhor can't answer questions yet";
pub const SKIPPED: &str = "Skipped in Markhor";

impl SessionApi {
    /* "always" only on allow-for-session */
    pub async fn reply_permission(
        &self,
        session: &str,
        permission: &str,
        answer: ApprovalAnswer,
    ) -> Result<(), String> {
        if !is_native_id(session, "ses") || !is_native_id(permission, "per") {
            return Err(format!(
                "unsafe permission ids {session:.40} {permission:.40}"
            ));
        }

        let path = self.path(session, &format!("/permission/{permission}/reply"));

        let body = match answer {
            ApprovalAnswer::Allow => json!({ "decision": "once" }),
            ApprovalAnswer::AllowSession => json!({ "decision": "always" }),
            ApprovalAnswer::Deny => json!({ "decision": "reject", "message": DENIED }),
        };

        let reply = self
            .call("POST", &path, Some(&body))
            .await
            .map_err(|error| error.to_string())?;

        success_json(&reply, "permission reply").map(|_| ())
    }

    /* the bus never replays a missed ask */
    pub async fn list_pending(&self, session: &str, kind: &str) -> Result<Vec<Value>, String> {
        if !is_native_id(session, "ses") {
            return Err(format!("unsafe session id {session:.40}"));
        }

        let path = self.path(session, &format!("/{kind}"));
        let reply = self
            .call("GET", &path, None)
            .await
            .map_err(|error| error.to_string())?;
        let value = success_json(&reply, &format!("{kind} list"))?;

        value
            .get("data")
            .and_then(Value::as_array)
            .cloned()
            .ok_or_else(|| format!("OpenCode {kind} list has no data"))
    }

    /* v2 questions are forms */
    pub async fn cancel_form(
        &self,
        session: &str,
        form: &str,
        message: &str,
    ) -> Result<(), String> {
        let path = form_path(
            session,
            form,
            &format!("?message={}", encode_directory(message)),
        )?;

        let reply = self
            .call("DELETE", &self.path(session, &path), None)
            .await
            .map_err(|error| error.to_string())?;

        success_json(&reply, "form cancel").map(|_| ())
    }

    pub async fn reply_form(&self, session: &str, form: &str, body: &Value) -> Result<(), String> {
        let path = form_path(session, form, "/reply")?;

        let reply = self
            .call("POST", &self.path(session, &path), Some(body))
            .await
            .map_err(|error| error.to_string())?;

        success_json(&reply, "form reply").map(|_| ())
    }
}

fn form_path(session: &str, form: &str, tail: &str) -> Result<String, String> {
    if !is_native_id(session, "ses") || !is_native_id(form, "") {
        return Err(format!("unsafe form ids {session:.40} {form:.40}"));
    }

    Ok(format!("/form/{form}{tail}"))
}
