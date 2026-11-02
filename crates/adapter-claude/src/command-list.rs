use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::agent_commands::{AgentCommand, AgentCommandKind};
use serde_json::{Value, json};
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::task::JoinHandle;
use tokio::time::timeout;

use crate::claude_binary::resolve_binary;
use crate::refresh_lock::RefreshLock;

const REQUEST_ID: &str = "markhor-commands";
#[path = "command-probe.rs"]
mod probe;

pub use probe::Parse;
use probe::ask;

/* the SDK's handshake; no prompt is sent */
pub fn initialize_line() -> String {
    json!({
        "type": "control_request",
        "request_id": REQUEST_ID,
        "request": { "subtype": "initialize" },
    })
    .to_string()
}

fn command(item: &Value) -> Option<AgentCommand> {
    let name = item.get("name")?.as_str()?.trim_start_matches('/');
    let description = item
        .get("description")
        .and_then(Value::as_str)
        .filter(|text| !text.trim().is_empty());

    (!name.is_empty()).then(|| AgentCommand {
        name: name.to_owned(),
        description: description.map(str::to_owned),
        kind: AgentCommandKind::Command,
    })
}

/* None: not our answer yet */
pub fn control_answer(line: &str) -> Option<Result<Value, String>> {
    let value: Value = serde_json::from_str(line).ok()?;
    let response = value.get("response")?;

    if value.get("type")? != "control_response" || response.get("request_id")? != REQUEST_ID {
        return None;
    }

    if response.get("subtype").and_then(Value::as_str) == Some("error") {
        let error = response
            .get("error")
            .and_then(Value::as_str)
            .unwrap_or("no reason given");

        return Some(Err(format!("claude refused the handshake: {error}")));
    }

    Some(Ok(response.get("response").cloned().unwrap_or(Value::Null)))
}

pub fn parse_answer(line: &str) -> Option<Result<Vec<AgentCommand>, String>> {
    let answer = control_answer(line)?;

    Some(answer.and_then(|found| {
        found
            .get("commands")
            .and_then(Value::as_array)
            .map(|items| items.iter().filter_map(command).collect())
            .ok_or_else(|| "claude's handshake lists no commands".to_owned())
    }))
}

pub fn probe_commands(
    configured: &Path,
    cwd: &Path,
    config_root: Option<&Path>,
) -> ProbeReply<Vec<AgentCommand>> {
    let answer = Answering {
        parse: parse_answer,
        recover: Err,
        limit: None,
    };

    probe_handshake(configured, cwd, config_root, answer)
}

/* limit: answer early; cleanup finishes on its own */
pub struct Answering<T> {
    pub parse: Parse<T>,
    pub recover: fn(ProbeError) -> Result<T, ProbeError>,
    pub limit: Option<Duration>,
}

async fn settled<T>(
    work: JoinHandle<Result<T, ProbeError>>,
    limit: Option<Duration>,
) -> Result<T, ProbeError> {
    let joined = match limit {
        Some(limit) => timeout(limit, work)
            .await
            .map_err(|_| ProbeError::Failed("claude did not answer in time".to_owned()))?,
        None => work.await,
    };

    joined.map_err(|error| ProbeError::Failed(format!("claude probe stopped: {error}")))?
}

pub fn probe_handshake<T: Send + 'static>(
    configured: &Path,
    cwd: &Path,
    config_root: Option<&Path>,
    answer: Answering<T>,
) -> ProbeReply<T> {
    let Answering {
        parse,
        recover,
        limit,
    } = answer;
    let binary = match resolve_binary(configured, std::env::var_os("PATH")) {
        Ok(binary) => binary,
        Err(error) => return probe_answer(recover(ProbeError::Unavailable(error.to_string()))),
    };
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(recover(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let cwd = cwd.to_path_buf();
    let refresh = RefreshLock::in_config(config_root);

    runtime.spawn(async move {
        let work = tokio::spawn(ask(binary, cwd, refresh, parse));
        let answer = settled(work, limit).await.or_else(recover);

        if reply.send(answer).is_err() {
            tracing::debug!("claude handshake answered after its caller left");
        }
    });

    receiver
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_handshake_answer_counts_and_names_lose_their_slash() {
        let other =
            r#"{"type":"control_response","response":{"request_id":"x","subtype":"success"}}"#;
        let ours = r#"{"type":"control_response","response":{"subtype":"success","request_id":"markhor-commands","response":{"commands":[{"name":"/review","description":"Review"},{"name":"compact","description":""},{"name":""}]}}}"#;
        let commands = parse_answer(ours).unwrap().unwrap();

        assert!(parse_answer(other).is_none());
        assert!(parse_answer("not json").is_none());
        assert_eq!(commands.len(), 2);
        assert_eq!(commands[0].name, "review");
        assert_eq!(commands[1].description, None);
    }

    #[test]
    fn a_refused_handshake_is_a_failure_not_an_empty_list() {
        let refused = r#"{"type":"control_response","response":{"subtype":"error","request_id":"markhor-commands","error":"bad"}}"#;

        assert!(parse_answer(refused).unwrap().is_err());
    }
}
