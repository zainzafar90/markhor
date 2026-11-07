use std::future::Future;
use std::path::Path;
use std::time::Duration;

use markhor_contract::adapter::{ProbeError, ProbeReply, probe_answer};
use markhor_contract::agent_mcp::TurnSpawn;
use markhor_contract::stderr_drain::StderrDrain;
use markhor_contract::stderr_tail::StderrTail;
use markhor_contract::usage_limits::ObservedLimits;
use serde_json::{Value, json};
use tokio::io::{AsyncBufReadExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::group::ProcessGroup;
use crate::launch::{APP_SERVER, resolve_binary, spawn_app_server};
use crate::rate_limits::probed_limits;
use crate::reconcile::{response, send};
use crate::wire::{INITIALIZE_ID, initialize_line, initialized_line, request_line};

#[path = "mcp-login.rs"]
mod login;

pub use login::spawn_mcp_login;

pub const PROBE_LIMIT: Duration = Duration::from_secs(5);

const FIRST_PROBE_ID: u64 = 10;

pub struct Rpc {
    stdin: ChildStdin,
    lines: Lines<BufReader<ChildStdout>>,
    next_id: u64,
}

impl Rpc {
    async fn start(child: &mut Child) -> Result<Self, String> {
        let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
            return Err("agent pipes unavailable".to_owned());
        };

        let mut lines = BufReader::new(stdout).lines();

        send(&mut stdin, &initialize_line(false)).await?;

        response(&mut lines, INITIALIZE_ID)
            .await?
            .map_err(|error| format!("codex initialize failed: {error}"))?;

        send(&mut stdin, &initialized_line()).await?;

        Ok(Self {
            stdin,
            lines,
            next_id: FIRST_PROBE_ID,
        })
    }

    pub async fn call(&mut self, method: &str, params: Value) -> Result<Value, String> {
        let id = self.next_id;

        self.next_id += 1;
        send(&mut self.stdin, &request_line(id, method, params)).await?;

        response(&mut self.lines, id)
            .await?
            .map_err(|error| format!("codex {method} failed: {error}"))
    }
}

/* config_dir: one account's folder; none: the Default account */
fn spawn_agent(
    binary: &Path,
    cwd: &Path,
    config_dir: Option<&Path>,
) -> Result<(Child, ProcessGroup), ProbeError> {
    let Some(cwd) = cwd.to_str() else {
        return Err(ProbeError::Failed("probe folder is not UTF-8".to_owned()));
    };

    let account = TurnSpawn {
        config_dir: config_dir.map(Path::to_path_buf),
        ..TurnSpawn::default()
    };

    let spawned = resolve_binary(binary, std::env::var_os("PATH"))
        .and_then(|binary| spawn_app_server(&binary, cwd, &APP_SERVER, &account));

    match spawned {
        Ok((child, group, _)) => Ok((child, group)),
        Err(error) => Err(ProbeError::Unavailable(error.to_string())),
    }
}

pub fn spawn_probe<T, F, Fut>(
    binary: &Path,
    cwd: &Path,
    config_dir: Option<&Path>,
    work: F,
) -> ProbeReply<T>
where
    T: Send + 'static,
    F: FnOnce(Rpc) -> Fut + Send + 'static,
    Fut: Future<Output = Result<T, String>> + Send + 'static,
{
    let Ok(runtime) = tokio::runtime::Handle::try_current() else {
        return probe_answer(Err(ProbeError::Failed("no tokio runtime".to_owned())));
    };

    let (child, group) = match spawn_agent(binary, cwd, config_dir) {
        Ok(spawned) => spawned,
        Err(error) => return probe_answer(Err(error)),
    };

    let (reply, receiver) = oneshot::channel();

    runtime.spawn(run_probe(child, group, work, reply));

    receiver
}

/* runs one read-only exchange, then kills the process */
async fn run_probe<T, F, Fut>(
    mut child: Child,
    group: ProcessGroup,
    work: F,
    reply: oneshot::Sender<Result<T, ProbeError>>,
) where
    F: FnOnce(Rpc) -> Fut,
    Fut: Future<Output = Result<T, String>>,
{
    let _drain = child
        .stderr
        .take()
        .map(|stderr| StderrDrain::start(stderr, StderrTail::default(), "codex"));

    let exchange = async {
        let rpc = Rpc::start(&mut child).await?;

        work(rpc).await
    };

    let answer = match timeout(PROBE_LIMIT, exchange).await {
        Ok(Ok(value)) => Ok(value),
        Ok(Err(reason)) => Err(ProbeError::Failed(reason)),
        Err(_) => Err(ProbeError::Failed(format!(
            "codex probe timed out after {}s",
            PROBE_LIMIT.as_secs()
        ))),
    };

    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap codex probe process"),
    }

    if reply.send(answer).is_err() {
        tracing::debug!("codex probe answered after its caller left");
    }
}

pub async fn read_limits(mut rpc: Rpc) -> Result<ObservedLimits, String> {
    let account = rpc.call("account/read", json!({})).await?;

    let read = rpc
        .call(
            "account/rateLimits/read",
            json!({ "excludeResetCreditDetails": true }),
        )
        .await?;

    Ok(probed_limits(&account, &read))
}
