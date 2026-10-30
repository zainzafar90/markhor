use std::time::Duration;

use markhor_contract::adapter::AdapterError;
use markhor_contract::agent_mcp::TurnSpawn;
use markhor_contract::reconcile::{ReconcileRequest, Reconciled};
use markhor_contract::stderr_drain::StderrDrain;
use markhor_contract::stderr_tail::StderrTail;
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout};
use tokio::sync::oneshot;
use tokio::time::timeout;

use crate::group::ProcessGroup;
use crate::launch::{APP_SERVER, resolve_binary, spawn_app_server};
use crate::reconcile_history::judge;
use crate::wire::{
    INITIALIZE_ID, Message, THREAD_ID, initialize_line, initialized_line, parse_message,
    thread_read_line,
};

type RpcOutcome = Result<Value, String>;

pub async fn reconcile_thread(
    mut child: Child,
    group: ProcessGroup,
    request: &ReconcileRequest,
    limit: Duration,
) -> Reconciled {
    let _drain = child
        .stderr
        .take()
        .map(|stderr| StderrDrain::start(stderr, StderrTail::default(), "codex"));

    let thread = &request.native_session_id.0;

    let answer = match timeout(limit, read_history(&mut child, thread)).await {
        Ok(Ok(outcome)) => judge(outcome, request),
        Ok(Err(reason)) => Reconciled::Unknown { reason },
        Err(_) => Reconciled::Unknown {
            reason: format!("codex history read timed out after {limit:?}"),
        },
    };

    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap codex reconcile process"),
    }

    answer
}

async fn read_history(child: &mut Child, thread: &str) -> Result<RpcOutcome, String> {
    let (Some(mut stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        return Err("agent pipes unavailable".to_owned());
    };

    let mut lines = BufReader::new(stdout).lines();

    send(&mut stdin, &initialize_line()).await?;

    if let Err(error) = response(&mut lines, INITIALIZE_ID).await? {
        return Err(format!("codex initialize failed: {error}"));
    }

    send(&mut stdin, &initialized_line()).await?;
    send(&mut stdin, &thread_read_line(thread)).await?;

    response(&mut lines, THREAD_ID).await
}

pub async fn send(stdin: &mut ChildStdin, line: &str) -> Result<(), String> {
    let written = async {
        stdin.write_all(line.as_bytes()).await?;
        stdin.write_all(b"\n").await?;
        stdin.flush().await
    };

    written
        .await
        .map_err(|error| format!("codex stdin write failed: {error}"))
}

pub async fn response(
    lines: &mut Lines<BufReader<ChildStdout>>,
    id: u64,
) -> Result<RpcOutcome, String> {
    loop {
        let line = lines
            .next_line()
            .await
            .map_err(|error| format!("codex output unreadable: {error}"))?
            .ok_or_else(|| "codex exited before answering".to_owned())?;

        match parse_message(&line) {
            Ok(Some(Message::Response {
                id: Some(got),
                outcome,
            })) if got == id => return Ok(outcome),
            Ok(_) => continue,
            Err(error) => tracing::debug!(%error, "ignored non-JSON codex line"),
        }
    }
}

/* spawns app-server to read the thread; the answer comes on the receiver */
pub fn start_reconcile(
    binary: &std::path::Path,
    limit: Duration,
    request: ReconcileRequest,
) -> Result<oneshot::Receiver<Reconciled>, AdapterError> {
    let (sender, receiver) = oneshot::channel();

    /* Codex never picks a non-UUID id */
    if !request.resume && uuid::Uuid::parse_str(&request.native_session_id.0).is_err() {
        let _ = sender.send(Reconciled::NotStarted {
            evidence: "codex never assigned this thread".to_owned(),
        });

        return Ok(receiver);
    }

    if !std::path::Path::new(&request.cwd).is_dir() {
        return Err(AdapterError::InvalidRequest(
            "cwd is not an existing directory".to_owned(),
        ));
    }

    let binary = resolve_binary(binary, std::env::var_os("PATH"))?;

    let runtime = tokio::runtime::Handle::try_current()
        .map_err(|error| AdapterError::Spawn(format!("no tokio runtime: {error}")))?;

    let account = TurnSpawn {
        config_dir: request.config_dir.clone(),
        ..TurnSpawn::default()
    };
    let (child, group, _) = spawn_app_server(&binary, &request.cwd, &APP_SERVER, &account)?;

    runtime.spawn(async move {
        let answer = reconcile_thread(child, group, &request, limit).await;

        if sender.send(answer).is_err() {
            tracing::debug!("reconcile answer had no listener");
        }
    });

    Ok(receiver)
}
