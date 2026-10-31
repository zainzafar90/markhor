use serde_json::Value;

use crate::http::encode_directory;
use crate::session_api::{SessionApi, success_json};

const PAGE: &str = "200";
/* ponytail: one page; longer turns reconcile partially */
const MESSAGE_WINDOW: usize = 200;
/* ponytail: caps a fork-point search at 10,000 messages */
const HISTORY_PAGES: usize = 50;
const MAX_PAGES: usize = 5;

#[derive(Debug, Clone, PartialEq)]
pub enum Lookup {
    /* oldest first, back to the window start */
    Found(Vec<Value>),
    SessionMissing,
}

pub fn created(message: &Value) -> Option<f64> {
    message.pointer("/time/created").and_then(Value::as_f64)
}

impl SessionApi {
    /* oldest first, newest page only */
    pub async fn messages(&self) -> Result<Vec<Value>, String> {
        let path = self.path(
            &self.session,
            &format!("/message?order=desc&limit={MESSAGE_WINDOW}"),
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

    /* oldest first, paged back until the message `id` is in */
    pub async fn history_back_to(&self, id: &str) -> Result<Vec<Value>, String> {
        let mut query = format!("order=desc&limit={MESSAGE_WINDOW}");
        let mut newest_first = Vec::new();

        for _ in 0..HISTORY_PAGES {
            let path = self.path(&self.session, &format!("/message?{query}"));
            let reply = self
                .call("GET", &path, None)
                .await
                .map_err(|error| format!("could not read OpenCode history: {error}"))?;
            let value = success_json(&reply, "message list")?;
            let messages = value
                .get("data")
                .and_then(Value::as_array)
                .ok_or("OpenCode message list has no data")?;
            let found = messages
                .iter()
                .any(|message| message.get("id").and_then(Value::as_str) == Some(id));

            newest_first.extend(messages.iter().cloned());

            match value.pointer("/cursor/next").and_then(Value::as_str) {
                Some(cursor) if !found => {
                    query = format!("cursor={}&limit={MESSAGE_WINDOW}", encode_directory(cursor));
                }
                _ => {
                    newest_first.reverse();

                    return Ok(newest_first);
                }
            }
        }

        Err(format!(
            "OpenCode history is longer than {HISTORY_PAGES} pages"
        ))
    }

    pub async fn holds_message(&self, id: &str) -> Result<bool, String> {
        let messages = self.messages().await?;

        Ok(messages
            .iter()
            .any(|message| message.get("id").and_then(Value::as_str) == Some(id)))
    }

    /* GET only: reconcile must never change the session */
    pub async fn history_since(&self, since: f64) -> Result<Lookup, String> {
        let mut query = format!("order=desc&limit={PAGE}");
        let mut newest_first = Vec::new();

        for page in 0..MAX_PAGES {
            let path = self.path(&self.session, &format!("/message?{query}"));
            let reply = self
                .call("GET", &path, None)
                .await
                .map_err(|error| format!("could not read OpenCode history: {error}"))?;

            if page == 0 && session_missing(reply.status, &reply.json()) {
                return Ok(Lookup::SessionMissing);
            }

            let value = success_json(&reply, "message list")?;
            let messages = value
                .get("data")
                .and_then(Value::as_array)
                .ok_or("OpenCode message list has no data")?;

            newest_first.extend(messages.iter().cloned());

            let covered = messages
                .last()
                .is_none_or(|oldest| created(oldest).is_some_and(|at| at < since));
            let next = value.pointer("/cursor/next").and_then(Value::as_str);

            match next {
                Some(cursor) if !covered => {
                    query = format!("cursor={}&limit={PAGE}", encode_directory(cursor));
                }
                _ => {
                    newest_first.reverse();

                    return Ok(Lookup::Found(newest_first));
                }
            }
        }

        Err(format!(
            "OpenCode history since dispatch is longer than {MAX_PAGES} pages"
        ))
    }
}

/* a bare 404 may be a wrong route */
pub(crate) fn session_missing(status: u16, body: &Result<Value, String>) -> bool {
    let tagged = body
        .as_ref()
        .ok()
        .and_then(|body| body.get("_tag"))
        .and_then(Value::as_str)
        == Some("SessionNotFoundError");

    status == 404 && tagged
}
