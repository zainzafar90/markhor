use std::path::{Path, PathBuf};
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::mcp_server_state::{LoginDone, McpLoginAsk, McpServerState};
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

#[path = "mcp-login-parts.rs"]
mod parts;

use parts::{authorization_url, checked_name, login_params, resume_params, states_of};

struct Login {
    server: String,
    cwd: PathBuf,
    thread: Option<String>,
    done: LoginDone,
}

pub fn spawn_mcp_login(binary: &Path, ask: McpLoginAsk<'_>) -> ProbeReply<String> {
    let server = ask.server;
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

    let (child, group) = match spawn_agent(binary, ask.cwd, ask.config_dir) {
        Ok(spawned) => spawned,
        Err(error) => return probe_answer(Err(error)),
    };
    let (reply, receiver) = oneshot::channel();

    let login = Login {
        server: server.to_owned(),
        cwd: ask.cwd.to_path_buf(),
        thread: ask.thread.map(str::to_owned),
        done: ask.done,
    };

    runtime.spawn(run_login(child, group, login, reply, permit));

    receiver
}

async fn run_login(
    mut child: Child,
    group: ProcessGroup,
    login: Login,
    reply: oneshot::Sender<Result<String, ProbeError>>,
    _permit: SemaphorePermit<'static>,
) {
    let _drain = child
        .stderr
        .take()
        .map(|stderr| StderrDrain::start(stderr, StderrTail::default(), "codex"));

    let opening = async {
        let mut rpc = Rpc::start(&mut child).await?;
        let thread = login.thread.as_deref();

        if let Some(thread) = thread {
            let resume = resume_params(thread, &login.cwd);

            rpc.call("thread/resume", resume).await?;
        }

        let params = login_params(&login.server, thread);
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
                rpc.until_login_done(&login.server),
            )
            .await;

            tracing::debug!(?waited, "codex mcp sign-in ended");

            if matches!(waited, Ok(Some(true))) {
                let states = rpc.fresh_states(login.thread.as_deref()).await;

                (login.done)(states);
            }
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
    /* empty if unreadable; caller still retires */
    async fn fresh_states(&mut self, thread: Option<&str>) -> Vec<McpServerState> {
        let Some(thread) = thread else {
            return Vec::new();
        };
        let params = json!({ "detail": "toolsAndAuthOnly", "threadId": thread });
        let listed = timeout(PROBE_LIMIT, self.call("mcpServerStatus/list", params)).await;

        match listed {
            Ok(Ok(result)) => states_of(&result),
            other => {
                tracing::debug!(
                    timed_out = other.is_err(),
                    "codex mcp status after sign-in unreadable"
                );

                Vec::new()
            }
        }
    }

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
