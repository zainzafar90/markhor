use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::process::Command;
use tokio::runtime::Handle;
use tokio::sync::oneshot;
use tokio::time::timeout;
use zenro_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use zenro_contract::agent_commands::{AgentCommand, AgentCommandKind};

use crate::claude_binary::resolve_binary;
use crate::group::ProcessGroup;
use crate::launch::NESTED_MARKERS;
use crate::refresh_lock::RefreshLock;

const REQUEST_ID: &str = "zenro-commands";
const PROBE_LIMIT: Duration = Duration::from_secs(4);
const ARGS: [&str; 6] = [
    "-p",
    "--input-format",
    "stream-json",
    "--output-format",
    "stream-json",
    "--verbose",
];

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
pub fn parse_answer(line: &str) -> Option<Result<Vec<AgentCommand>, String>> {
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

    let Some(items) = response
        .pointer("/response/commands")
        .and_then(Value::as_array)
    else {
        return Some(Err("claude's handshake lists no commands".to_owned()));
    };

    Some(Ok(items.iter().filter_map(command).collect()))
}

async fn ask(
    binary: PathBuf,
    cwd: PathBuf,
    refresh: RefreshLock,
) -> Result<Vec<AgentCommand>, ProbeError> {
    let failed = |what: &str, error: std::io::Error| ProbeError::Failed(format!("{what}: {error}"));
    let mut command = Command::new(&binary);

    command
        .args(ARGS)
        .current_dir(&cwd)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .process_group(0)
        .kill_on_drop(true);

    for marker in NESTED_MARKERS {
        command.env_remove(marker);
    }

    let mut child = command
        .spawn()
        .map_err(|error| failed("cannot start claude", error))?;
    /* dropping it kills the whole group */
    let _group = child.id().map(ProcessGroup::from_leader);
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err(ProbeError::Failed("claude has no pipes".to_owned()));
    };

    stdin
        .write_all(format!("{}\n", initialize_line()).as_bytes())
        .await
        .map_err(|error| failed("cannot write to claude", error))?;

    let mut lines = BufReader::new(stdout).lines();
    let answer = timeout(PROBE_LIMIT, async {
        while let Some(line) = lines.next_line().await? {
            if let Some(answer) = parse_answer(&line) {
                return Ok(answer);
            }
        }

        Ok(Err("claude exited before answering".to_owned()))
    })
    .await;

    refresh.settle().await;

    match answer {
        Ok(Ok(Ok(commands))) => Ok(commands),
        Ok(Ok(Err(reason))) => Err(ProbeError::Failed(reason)),
        Ok(Err(error)) => Err(failed("cannot read claude", error)),
        Err(_) => Err(ProbeError::Failed(
            "claude did not answer the handshake".to_owned(),
        )),
    }
}

pub fn probe_commands(
    configured: &Path,
    cwd: &Path,
    config_root: Option<&Path>,
) -> ProbeReply<Vec<AgentCommand>> {
    let binary = match resolve_binary(configured, std::env::var_os("PATH")) {
        Ok(binary) => binary,
        Err(error) => return probe_answer(Err(ProbeError::Unavailable(error.to_string()))),
    };
    let Ok(runtime) = Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };
    let (reply, receiver) = oneshot::channel();
    let cwd = cwd.to_path_buf();
    let refresh = RefreshLock::in_config(config_root);

    runtime.spawn(async move {
        if reply.send(ask(binary, cwd, refresh).await).is_err() {
            tracing::debug!("claude command list answered after its caller left");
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
        let ours = r#"{"type":"control_response","response":{"subtype":"success","request_id":"zenro-commands","response":{"commands":[{"name":"/review","description":"Review"},{"name":"compact","description":""},{"name":""}]}}}"#;
        let commands = parse_answer(ours).unwrap().unwrap();

        assert!(parse_answer(other).is_none());
        assert!(parse_answer("not json").is_none());
        assert_eq!(commands.len(), 2);
        assert_eq!(commands[0].name, "review");
        assert_eq!(commands[1].description, None);
    }

    #[test]
    fn a_refused_handshake_is_a_failure_not_an_empty_list() {
        let refused = r#"{"type":"control_response","response":{"subtype":"error","request_id":"zenro-commands","error":"bad"}}"#;

        assert!(parse_answer(refused).unwrap().is_err());
    }
}
