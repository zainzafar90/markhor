use std::collections::HashMap;
use std::time::Duration;

use markhor_contract::adapter::AdapterEvent;
use serde_json::Value;
use tokio::sync::mpsc;
use tokio::task::{AbortHandle, JoinSet};
use tokio::time::sleep;

use crate::drive::Driver;
use crate::http::Endpoint;
use crate::launch::is_native_id;
use crate::session_api::success_json;

const INTERVAL: Duration = Duration::from_millis(250);
const MAX_BACKOFF: Duration = Duration::from_secs(4);
const REQUEST_LIMIT: Duration = Duration::from_secs(3);

/* one poller per shell tool */
#[derive(Default)]
pub struct ShellPolls {
    tasks: JoinSet<()>,
    running: HashMap<String, AbortHandle>,
}

impl ShellPolls {
    pub fn stop(&mut self, tool: &str) {
        if let Some(handle) = self.running.remove(tool) {
            handle.abort();
        }
    }

    pub fn stop_all(&mut self) {
        self.tasks.abort_all();
        self.running.clear();
    }
}

/* GET /api/shell/:id/output?cursor=N: output from byte N on */
#[derive(Debug, PartialEq, Eq)]
pub struct ShellChunk {
    pub text: String,
    pub cursor: u64,
    pub size: u64,
}

pub fn shell_chunk(reply: &Value) -> Result<ShellChunk, String> {
    let data = reply.get("data").ok_or("shell output has no data")?;
    let number = |key: &str| data.get(key).and_then(Value::as_u64);

    Ok(ShellChunk {
        text: data
            .get("output")
            .and_then(Value::as_str)
            .ok_or("shell output has no text")?
            .to_owned(),
        cursor: number("cursor").ok_or("shell output has no cursor")?,
        size: number("size").unwrap_or(0),
    })
}

enum Fetch {
    Chunk(ShellChunk),
    Gone,
    Failed,
}

async fn fetch(endpoint: &Endpoint, directory: &str, shell: &str, cursor: u64) -> Fetch {
    let path = format!("/api/shell/{shell}/output?cursor={cursor}");
    let reply = match endpoint
        .call("GET", &path, Some(directory), None, REQUEST_LIMIT)
        .await
    {
        Ok(reply) => reply,
        Err(error) => {
            tracing::debug!(%error, "opencode shell output unreachable");

            return Fetch::Failed;
        }
    };

    if reply.status == 404 {
        return Fetch::Gone;
    }

    match success_json(&reply, "shell output").and_then(|json| shell_chunk(&json)) {
        Ok(chunk) => Fetch::Chunk(chunk),
        Err(error) => {
            tracing::debug!(%error, "opencode shell output unreadable");

            Fetch::Failed
        }
    }
}

async fn poll_shell(
    endpoint: Endpoint,
    directory: String,
    shell: String,
    tool_id: String,
    events: mpsc::Sender<AdapterEvent>,
) {
    let (mut cursor, mut delay) = (0, INTERVAL);

    loop {
        sleep(delay).await;

        match fetch(&endpoint, &directory, &shell, cursor).await {
            Fetch::Gone => return,
            Fetch::Failed => delay = (delay * 2).min(MAX_BACKOFF),
            Fetch::Chunk(chunk) => {
                delay = if chunk.cursor < chunk.size {
                    Duration::ZERO
                } else {
                    INTERVAL
                };
                cursor = chunk.cursor.max(cursor);

                if chunk.text.is_empty() {
                    continue;
                }

                let output = AdapterEvent::ToolOutput {
                    tool_id: tool_id.clone(),
                    delta: chunk.text,
                    replace: false,
                };

                if events.send(output).await.is_err() {
                    return;
                }
            }
        }
    }
}

impl Driver {
    /* a tool result stops its poller */
    pub(crate) fn track_shells(
        &mut self,
        shell: Option<(String, String)>,
        events: &[AdapterEvent],
    ) {
        for event in events {
            if let AdapterEvent::ToolResult { tool_id, .. } = event {
                self.shells.stop(tool_id);
            }
        }

        let Some((tool_id, shell)) = shell else {
            return;
        };

        let finished = self.normalizer.results.contains(&tool_id);

        if finished || self.shells.running.contains_key(&tool_id) || !is_native_id(&shell, "sh_") {
            return;
        }

        let poller = poll_shell(
            self.api.endpoint.clone(),
            self.api.directory.clone(),
            shell,
            tool_id.clone(),
            self.events.clone(),
        );
        let handle = self.shells.tasks.spawn(poller);

        self.shells.running.insert(tool_id, handle);
    }
}

#[cfg(test)]
#[path = "shell-live-tests.rs"]
mod tests;
