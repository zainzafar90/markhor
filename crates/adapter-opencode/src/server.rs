use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::time::Duration;

use tokio::time::Instant;

use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::{Child, ChildStderr};
use tokio::sync::{Mutex, oneshot, watch};

use crate::auth::{basic_authorization, new_password};
use crate::group::ProcessGroup;
use crate::http::Endpoint;
use crate::launch::serve_command;
use crate::listen::listening_port;
use crate::ready::wait_ready;

#[derive(Debug, Clone)]
pub struct Live {
    pub endpoint: Endpoint,
    pub exited: watch::Receiver<bool>,
}

impl Live {
    pub fn is_gone(&self) -> bool {
        *self.exited.borrow()
    }
}

struct ServerProcess {
    live: Live,
    /* dropping this kills the server's group */
    _stop: oneshot::Sender<()>,
}

pub struct ServerSlot {
    start_limit: Duration,
    current: Mutex<Option<ServerProcess>>,
}

impl ServerSlot {
    pub fn new(start_limit: Duration) -> Self {
        Self {
            start_limit,
            current: Mutex::new(None),
        }
    }

    /* starts or restarts the one shared server */
    pub async fn acquire(&self, binary: &Path, cwd: &str) -> Result<Live, String> {
        let mut current = self.current.lock().await;

        if let Some(process) = current.as_ref()
            && !process.live.is_gone()
        {
            return Ok(process.live.clone());
        }

        *current = None;

        let process = start(binary, cwd, self.start_limit).await?;
        let live = process.live.clone();

        *current = Some(process);

        Ok(live)
    }
}

async fn start(binary: &Path, cwd: &str, limit: Duration) -> Result<ServerProcess, String> {
    let deadline = Instant::now() + limit;
    let password = new_password();

    let mut child = serve_command(binary, &password, cwd)
        .spawn()
        .map_err(|error| format!("could not start {}: {error}", binary.display()))?;

    let group = match child.id().map(ProcessGroup::from_leader) {
        Some(Ok(group)) => group,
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

    tokio::spawn(reap(child, group, stop_rx, exited_tx));

    let Some(stdout) = stdout else {
        return Err("opencode stdout unavailable".to_owned());
    };

    let port = listening_port(stdout, limit, password.clone()).await?;
    let process = ServerProcess {
        live: Live {
            endpoint: Endpoint {
                addr: SocketAddr::from((Ipv4Addr::LOCALHOST, port)),
                authorization: basic_authorization(&password),
            },
            exited: exited_rx,
        },
        _stop: stop_tx,
    };

    wait_ready(
        &process.live,
        deadline.saturating_duration_since(Instant::now()),
    )
    .await?;

    Ok(process)
}

async fn reap(
    mut child: Child,
    group: ProcessGroup,
    mut stop: oneshot::Receiver<()>,
    exited: watch::Sender<bool>,
) {
    tokio::select! {
        status = child.wait() => tracing::warn!(?status, "opencode server exited"),
        _ = &mut stop => tracing::debug!("stopping opencode server"),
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
