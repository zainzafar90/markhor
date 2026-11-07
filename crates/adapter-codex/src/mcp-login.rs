use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::stderr_drain::StderrDrain;
use markhor_contract::stderr_tail::StderrTail;
use serde_json::{Value, json};
use tokio::process::Child;
use tokio::sync::{Semaphore, SemaphorePermit, oneshot};
use tokio::time::timeout;

use super::{PROBE_LIMIT, Rpc, spawn_agent};
use crate::group::ProcessGroup;
use crate::wire::{Message, parse_message, text_at};

/* callback listener lifetime */
const LOGIN_SECS: u64 = 300;

const MAX_NAME: usize = 200;

/* sign-ins in flight, each holding a process */
static LOGINS: Semaphore = Semaphore::const_new(2);

fn checked_name(name: &str) -> Result<(), String> {
    if name.is_empty() || name.len() > MAX_NAME || name.chars().any(char::is_control) {
        return Err("not a usable MCP server name".to_owned());
    }

    Ok(())
}

fn authorization_url(result: &Value) -> Result<String, String> {
    let url = text_at(result, "/authorizationUrl");

    if url.is_empty() {
        return Err("codex returned no sign-in URL".to_owned());
    }

    Ok(url.to_owned())
}

pub fn spawn_mcp_login(binary: &Path, cwd: &Path, server: &str) -> ProbeReply<String> {
    let failed = |reason: &str| probe_answer(Err(ProbeError::Failed(reason.to_owned())));

    if let Err(reason) = checked_name(server) {
        return failed(&reason);
    }

    let Ok(permit) = LOGINS.try_acquire() else {
        return probe_answer(Err(ProbeError::Unavailable(
            "another MCP sign-in is in progress".to_owned(),
        )));
    };

    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return failed("no tokio runtime");
    };

    let (child, group) = match spawn_agent(binary, cwd, None) {
        Ok(spawned) => spawned,
        Err(error) => return probe_answer(Err(error)),
    };
    let (reply, receiver) = oneshot::channel();

    runtime.spawn(run_login(child, group, server.to_owned(), reply, permit));

    receiver
}

async fn run_login(
    mut child: Child,
    group: ProcessGroup,
    server: String,
    reply: oneshot::Sender<Result<String, ProbeError>>,
    _permit: SemaphorePermit<'static>,
) {
    let _drain = child
        .stderr
        .take()
        .map(|stderr| StderrDrain::start(stderr, StderrTail::default(), "codex"));

    let opening = async {
        let mut rpc = Rpc::start(&mut child).await?;
        let params = json!({ "name": server, "timeoutSecs": LOGIN_SECS });
        let result = rpc.call("mcpServer/oauth/login", params).await?;

        Ok::<_, String>((rpc, authorization_url(&result)?))
    };

    match timeout(PROBE_LIMIT, opening).await {
        Ok(Ok((mut rpc, url))) => {
            if reply.send(Ok(url)).is_err() {
                tracing::debug!("codex sign-in answered after its caller left");
            }

            let waited = timeout(
                Duration::from_secs(LOGIN_SECS + 10),
                rpc.until_login_done(&server),
            )
            .await;

            tracing::debug!(?waited, "codex mcp sign-in ended");
        }
        Ok(Err(reason)) => {
            let _ = reply.send(Err(ProbeError::Failed(reason)));
        }
        Err(_) => {
            let _ = reply.send(Err(ProbeError::Failed(
                "codex sign-in timed out".to_owned(),
            )));
        }
    }

    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap codex sign-in process"),
    }
}

impl Rpc {
    async fn until_login_done(&mut self, server: &str) -> Option<bool> {
        while let Ok(Some(line)) = self.lines.next_line().await {
            let Ok(Some(Message::Notification { method, params })) = parse_message(&line) else {
                continue;
            };

            if method == "mcpServer/oauthLogin/completed" && text_at(&params, "/name") == server {
                return params.get("success").and_then(Value::as_bool);
            }
        }

        None
    }
}

#[cfg(test)]
#[path = "mcp-login-tests.rs"]
mod tests;
