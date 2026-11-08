use std::time::Duration;

use serde_json::{Value, json};

use crate::history_read::session_missing;
use crate::http::{Endpoint, HttpError, Reply};
use crate::launch::is_native_id;
use crate::payload::model_name;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionInfo {
    pub id: String,
    pub model: Option<String>,
    pub permissions: Vec<Value>,
    pub agent: Option<String>,
    pub directory: Option<String>,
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
    permissions: &[Value],
    limit: Duration,
) -> Result<SessionInfo, String> {
    let mut body = json!({ "location": { "directory": directory } });

    if let Some(model) = model {
        body["model"] = model;
    }

    if !permissions.is_empty() {
        body["permissions"] = Value::from(permissions.to_vec());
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

pub(crate) fn session_info(value: &Value) -> Result<SessionInfo, String> {
    let data = value.get("data").unwrap_or(value);

    let id = data
        .get("id")
        .and_then(Value::as_str)
        .filter(|id| is_native_id(id, "ses"))
        .ok_or("OpenCode returned no valid session id")?;

    Ok(SessionInfo {
        id: id.to_owned(),
        model: data.get("model").and_then(model_name),
        permissions: data
            .get("permissions")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
        agent: data.get("agent").and_then(Value::as_str).map(str::to_owned),
        directory: data
            .pointer("/location/directory")
            .and_then(Value::as_str)
            .map(str::to_owned),
    })
}

impl SessionApi {
    pub(crate) fn path(&self, session: &str, tail: &str) -> String {
        format!("/api/session/{session}{tail}")
    }

    pub(crate) async fn call(
        &self,
        method: &str,
        path: &str,
        body: Option<&Value>,
    ) -> Result<Reply, HttpError> {
        self.endpoint
            .call(method, path, Some(&self.directory), body, self.limit)
            .await
    }

    /* None: OpenCode no longer has the session */
    pub async fn info(&self) -> Result<Option<SessionInfo>, String> {
        let reply = self
            .call("GET", &self.path(&self.session, ""), None)
            .await
            .map_err(|error| format!("could not read the OpenCode session: {error}"))?;

        if session_missing(reply.status, &reply.json()) {
            return Ok(None);
        }

        session_info(&success_json(&reply, "session lookup")?).map(Some)
    }

    pub async fn set_model(&self, model: Value) -> Result<(), String> {
        let body = json!({ "model": model });

        let reply = self
            .call("POST", &self.path(&self.session, "/model"), Some(&body))
            .await
            .map_err(|error| format!("could not set the OpenCode model: {error}"))?;

        success_json(&reply, "model change").map(|_| ())
    }

    pub async fn set_agent(&self, agent: &str) -> Result<(), String> {
        let body = json!({ "agent": agent });

        let reply = self
            .call("POST", &self.path(&self.session, "/agent"), Some(&body))
            .await
            .map_err(|error| format!("could not switch the OpenCode agent: {error}"))?;

        success_json(&reply, "agent switch").map(|_| ())
    }

    /* replaces the whole ruleset */
    pub async fn set_permissions(&self, permissions: Vec<Value>) -> Result<(), String> {
        let body = json!({ "permissions": permissions });

        let reply = self
            .call("PATCH", &self.path(&self.session, ""), Some(&body))
            .await
            .map_err(|error| format!("could not set OpenCode permissions: {error}"))?;

        success_json(&reply, "permission update").map(|_| ())
    }

    /* queued too: OpenCode would steer by default */
    pub async fn compact(self) -> Result<Reply, HttpError> {
        let body = json!({ "delivery": "queue" });

        self.call("POST", &self.path(&self.session, "/compact"), Some(&body))
            .await
    }

    pub async fn interrupt(&self) -> Result<bool, String> {
        self.interrupt_session(&self.session).await
    }

    pub async fn interrupt_session(&self, session: &str) -> Result<bool, String> {
        let reply = self
            .call("POST", &self.path(session, "/interrupt"), None)
            .await
            .map_err(|error| error.to_string())?;

        let value = success_json(&reply, "interrupt")?;
        let data = value.get("data").unwrap_or(&value);

        Ok(data
            .get("interrupted")
            .and_then(Value::as_bool)
            .unwrap_or(false))
    }
}
