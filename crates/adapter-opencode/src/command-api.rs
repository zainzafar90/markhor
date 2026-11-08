/* ported from T3 Code (MIT): packages/provider-opencode/src/server/v2/adapter.ts (commandOf, command.list, session.command) */
use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, TurnRequest, probe_answer};
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind, compact_command};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::oneshot;

use crate::http::{Endpoint, HttpError, Reply};
use crate::server::ServerSlot;
use crate::session_api::{SessionApi, success_json};

const MAX_COMMANDS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SlashCommand {
    pub name: String,
    pub text: String,
}

/* /name then its arguments, as typed */
pub fn slash_command(text: &str) -> Option<SlashCommand> {
    let body = text.trim().strip_prefix('/')?;
    let (name, rest) = body.split_once(char::is_whitespace).unwrap_or((body, ""));

    (!name.is_empty()).then(|| SlashCommand {
        name: name.to_owned(),
        text: rest.trim_start().to_owned(),
    })
}

/* compact is routed by Markhor, never listed twice */
pub fn parse_commands(reply: &Value) -> Result<Vec<AgentCommand>, String> {
    let items = reply
        .get("data")
        .unwrap_or(reply)
        .as_array()
        .ok_or("OpenCode command list is not an array")?;
    let mut commands = vec![compact_command()];

    for item in items.iter().take(MAX_COMMANDS) {
        let name = item.get("name").and_then(Value::as_str).unwrap_or_default();

        if name.is_empty() || commands.iter().any(|known| known.name == name) {
            continue;
        }

        commands.push(AgentCommand {
            name: name.to_owned(),
            description: item
                .get("description")
                .and_then(Value::as_str)
                .filter(|text| !text.trim().is_empty())
                .map(str::to_owned),
            kind: AgentCommandKind::Command,
        });
    }

    Ok(commands)
}

async fn list_commands(
    endpoint: &Endpoint,
    directory: &str,
    limit: Duration,
) -> Result<Vec<AgentCommand>, String> {
    let reply = endpoint
        .call("GET", "/api/command", Some(directory), None, limit)
        .await
        .map_err(|error| format!("could not list OpenCode commands: {error}"))?;

    parse_commands(&success_json(&reply, "command list")?)
}

/* never starts a server; idle lists only compact */
pub fn probe_commands(
    server: &ServerSlot,
    cwd: &Path,
    limit: Duration,
) -> ProbeReply<Vec<AgentCommand>> {
    let Some(live) = server.running() else {
        return probe_answer(Ok(vec![compact_command()]));
    };
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let directory = cwd.to_string_lossy().into_owned();

    runtime.spawn(async move {
        let answer = list_commands(&live.endpoint, &directory, limit)
            .await
            .map_err(ProbeError::Failed);

        if reply.send(answer).is_err() {
            tracing::debug!("opencode command list answered after its caller left");
        }
    });

    receiver
}

/* bare text only; images and compaction go as prompts */
pub async fn command_for(
    api: &SessionApi,
    request: &TurnRequest,
    files: &[Value],
) -> Option<SlashCommand> {
    if request.compacts() || !files.is_empty() || !request.images.is_empty() {
        return None;
    }

    listed_command(api, &request.text).await
}

/* none: plain text, or a name OpenCode does not list */
async fn listed_command(api: &SessionApi, text: &str) -> Option<SlashCommand> {
    let command = slash_command(text)?;

    match list_commands(&api.endpoint, &api.directory, api.limit).await {
        Ok(commands) if commands.iter().any(|known| known.name == command.name) => Some(command),
        Ok(_) => None,
        Err(error) => {
            tracing::warn!(%error, "sending a slash text as a plain prompt");

            None
        }
    }
}

impl SessionApi {
    /* OpenCode expands the template; our message id is not taken */
    pub async fn command(self, command: SlashCommand) -> Result<Reply, HttpError> {
        let body = json!({ "name": command.name, "text": command.text });

        self.call("POST", &self.path(&self.session, "/command"), Some(&body))
            .await
    }
}

#[cfg(test)]
#[path = "command-api-tests.rs"]
mod tests;
