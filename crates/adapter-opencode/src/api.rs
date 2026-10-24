use std::time::Duration;

use serde_json::{Value, json};

use crate::http::{Endpoint, HttpError, Reply};
use crate::launch::is_native_id;
use crate::normalize::NO_APPROVALS;
use crate::payload::model_name;

/* ponytail: one page; longer turns reconcile partially */
const RECONCILE_PAGE: &str = "200";

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionInfo {
    pub id: String,
    pub model: Option<String>,
}

#[derive(Debug, Clone)]
pub struct SessionApi {
    pub endpoint: Endpoint,
    pub session: String,
    pub directory: String,
    pub limit: Duration,
}

pub async fn create_session(
    endpoint: &Endpoint,
    directory: &str,
    model: Option<Value>,
    limit: Duration,
) -> Result<SessionInfo, String> {
    let mut body = json!({ "location": { "directory": directory } });

    if let Some(model) = model {
        body["model"] = model;
    }

    let reply = endpoint
        .call("POST", "/api/session", Some(directory), Some(&body), limit)
        .await
        .map_err(|error| format!("could not create an OpenCode session: {error}"))?;

    session_info(&success_json(&reply, "session create")?)
}

pub fn success_json(reply: &Reply, what: &str) -> Result<Value, String> {
    if !reply.is_success() {
        return Err(format!("OpenCode {what} failed: {}", reply.excerpt()));
    }

    reply
        .json()
        .map_err(|error| format!("OpenCode {what}: {error}"))
}

fn session_info(value: &Value) -> Result<SessionInfo, String> {
    let data = value.get("data").unwrap_or(value);

    let id = data
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| is_native_id(id, "ses"))
        .ok_or("OpenCode returned no valid session id")?;

    Ok(SessionInfo {
        id: id.to_owned(),
        model: data.get("model").and_then(model_name),
    })
}

impl SessionApi {
    fn path(&self, session: &str, tail: &str) -> String {
        format!("/api/session/{session}{tail}")
    }

    async fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Reply, HttpError> {
        self.endpoint
            .call(method, path, Some(&self.directory), body, self.limit)
            .await
    }

    pub async fn info(&self) -> Result<SessionInfo, String> {
        let reply = self
            .call("GET", &self.path(&self.session, ""), None)
            .await
            .map_err(|error| format!("could not read the OpenCode session: {error}"))?;

        session_info(&success_json(&reply, "session lookup")?)
    }

    pub async fn set_model(&self, model: Value) -> Result<(), String> {
        let body = json!({ "model": model });

        let reply = self
            .call("POST", &self.path(&self.session, "/model"), Some(&body))
            .await
            .map_err(|error| format!("could not set the OpenCode model: {error}"))?;

        success_json(&reply, "model change").map(|_| ())
    }

    /* queue, never the server's default steer */
    pub async fn prompt(self, text: String) -> Result<Reply, HttpError> {
        let body = json!({ "text": text, "delivery": "queue" });

        self.call("POST", &self.path(&self.session, "/prompt"), Some(&body))
            .await
    }

    pub async fn interrupt(&self) -> Result<bool, String> {
        let reply = self
            .call("POST", &self.path(&self.session, "/interrupt"), None)
            .await
            .map_err(|error| error.to_string())?;

        let value = success_json(&reply, "interrupt")?;
        let data = value.get("data").unwrap_or(&value);

        Ok(data
            .get("interrupted")
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }

    pub async fn reject_permission(&self, session: &str, permission: &str) -> Result<(), String> {
        if !is_native_id(session, "ses") || !is_native_id(permission, "per") {
            return Err(format!(
                "unsafe permission ids {session:.40} {permission:.40}"
            ));
        }

        let path = self.path(session, &format!("/permission/{permission}/reply"));
        let body = json!({ "decision": "reject", "message": NO_APPROVALS });

        let reply = self
            .call("POST", &path, Some(&body))
            .await
            .map_err(|error| error.to_string())?;

        success_json(&reply, "permission reply").map(|_| ())
    }

    /* oldest first, newest page only */
    pub async fn messages(&self) -> Result<Vec<Value>, String> {
        let path = self.path(
            &self.session,
            &format!("/message?order=desc&limit={RECONCILE_PAGE}"),
        );

        let reply = self
            .call("GET", &path, None)
            .await
            .map_err(|error| format!("could not read OpenCode messages: {error}"))?;

        let value = success_json(&reply, "message list")?;

        let mut messages = value
            .get("data")
            .and_then(Value::as_array)
            .cloned()
            .ok_or("OpenCode message list has no data")?;

        messages.reverse();

        Ok(messages)
    }
}
