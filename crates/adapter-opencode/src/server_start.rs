use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::time::Duration;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStderr, ChildStdout};
use tokio::sync::{oneshot, watch};
use tokio::time::Instant;

use crate::auth::{basic_authorization, new_password};
use crate::group::ProcessGroup;
use crate::http::Endpoint;
use crate::launch::serve_command;
use crate::listen::listening_port;
use crate::ready::wait_ready;
use crate::server::{Live, ServerProcess};

pub fn spawn_server(binary: &Path, cwd: &str, limit: Duration) -> Result<ServerProcess, String> {
    let password = new_password();

    let mut child = serve_command(binary, &password, cwd)
        .spawn()
        .map_err(|error| format!("could not start {}: {error}", binary.display()))?;

    let leader = child.id();

    let (group, leader) = match leader.map(|pid| (ProcessGroup::from_leader(pid), pid)) {
        Some((Ok(group), pid)) => (group, pid),
        _ => {
            if let Err(error) = child.start_kill() {
                tracing::warn!(%error, "could not kill unowned opencode child");
            }

            return Err("opencode process group unavailable".to_owned());
        }
    };

    if let Some(stderr) = child.stderr.take() {
        tokio::spawn(log_stderr(stderr, password.clone()));
    }

    let stdout = child.stdout.take();

    let (exited_tx, exited_rx) = watch::channel(false);
    let (stop_tx, stop_rx) = oneshot::channel();
    let (abort_tx, abort_rx) = oneshot::channel();
    let (ready_tx, ready_rx) = watch::channel(None);

    tokio::spawn(reap(child, group, stop_rx, abort_rx, exited_tx));

    let startup = Startup {
        stdout,
        password,
        limit,
        exited: exited_rx.clone(),
    };

    tokio::spawn(report_ready(startup, ready_tx, abort_tx));

    Ok(ServerProcess {
        group: leader,
        ready: ready_rx,
        exited: exited_rx,
        _stop: stop_tx,
    })
}

struct Startup {
    stdout: Option<ChildStdout>,
    password: String,
    limit: Duration,
    exited: watch::Receiver<bool>,
}

async fn report_ready(
    startup: Startup,
    ready: watch::Sender<Option<Result<Live, String>>>,
    abort: oneshot::Sender<()>,
) {
    let result = connect(startup).await;

    if result.is_err() {
        let _ = abort.send(());
    }

    ready.send_replace(Some(result));
}

async fn connect(startup: Startup) -> Result<Live, String> {
    let deadline = Instant::now() + startup.limit;

    let Some(stdout) = startup.stdout else {
        return Err("opencode stdout unavailable".to_owned());
    };

    let port = listening_port(stdout, startup.limit, startup.password.clone()).await?;
    let live = Live {
        endpoint: Endpoint {
            addr: SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
            authorization: basic_authorization(&startup.password),
        },
        exited: startup.exited,
    };

    wait_ready(&live, deadline.saturating_duration_since(Instant::now())).await?;

    Ok(live)
}

async fn reap(
    mut child: Child,
    group: ProcessGroup,
    mut stop: oneshot::Receiver<()>,
    mut abort: oneshot::Receiver<()>,
    exited: watch::Sender<bool>,
) {
    tokio::select! {
        status = child.wait() => tracing::warn!(?status, "opencode server exited"),
        _ = &mut stop => tracing::debug!("stopping opencode server"),
        Ok(()) = &mut abort => tracing::debug!("opencode server failed to start"),
    }

    exited.send_replace(true);
    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap opencode server"),
    }
}

async fn log_stderr(stderr: ChildStderr, password: String) {
    let mut lines = BufReader::new(stderr).lines();

    loop {
        match lines.next_line().await {
            Ok(Some(line)) => {
                let line = line.replace(&password, "[redacted]");

                tracing::debug!(%line, "opencode stderr");
            }
            Ok(None) => return,
            Err(error) => {
                tracing::debug!(%error, "opencode stderr read failed");

                return;
            }
        }
    }
}
