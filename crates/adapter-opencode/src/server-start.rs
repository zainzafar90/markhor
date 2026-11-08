use std::net::{Ipv4Addr, SocketAddr};
use std::path::Path;
use std::sync::Arc;
use std::time::Duration;

use markhor_contract::adapter::AdapterNotes;
use markhor_contract::stderr_drain::StderrDrain;
use tokio::process::{Child, ChildStdout};
use tokio::sync::{oneshot, watch};
use tokio::time::{Instant, timeout};

use crate::auth::{basic_authorization, new_password};
use crate::group::ProcessGroup;
use crate::http::Endpoint;
use crate::launch::serve_command;
use crate::listen::listening_port;
use crate::ready::wait_ready;
use crate::server::{Live, ServerProcess};
use crate::server_diagnostics::ServerDiagnostics;
use crate::server_gate::Gate;
use crate::server_lease::Usage;
use crate::server_register::{Receipt, announce, recorded};

const EXIT_SETTLE: Duration = Duration::from_millis(500);

/* detached tools may hold stderr open */
const DRAIN_BOUND: Duration = Duration::from_millis(200);

/* with notes, expose the server only once recorded */
pub fn spawn_server(
    binary: &Path,
    cwd: &str,
    limit: Duration,
    notes: Option<&AdapterNotes>,
) -> Result<ServerProcess, String> {
    let password = new_password();

    let mut child = serve_command(binary, &password, cwd)
        .spawn()
        .map_err(|error| format!("could not start {}: {error}", binary.display()))?;

    let leader = child.id();
    let gate = child.stdin.take().map(Gate::new);

    let (group, leader) = match leader.map(|pid| (ProcessGroup::from_leader(pid), pid)) {
        Some((Ok(group), pid)) => (group, pid),
        _ => {
            if let Err(error) = child.start_kill() {
                tracing::warn!(%error, "could not kill unowned opencode child");
            }

            return Err("opencode process group unavailable".to_owned());
        }
    };

    /* dropping an unreported group here kills it */
    let receipt = notes.map(|notes| announce(notes, leader)).transpose()?;

    let diagnostics = ServerDiagnostics::default();

    let drain = child.stderr.take().map(|stderr| {
        StderrDrain::own(tokio::spawn(
            diagnostics.clone().drain(stderr, password.clone()),
        ))
    });

    let stdout = child.stdout.take();

    let (exited_tx, exited_rx) = watch::channel(false);
    let (stop_tx, stop_rx) = oneshot::channel();
    let (abort_tx, abort_rx) = oneshot::channel();
    let (ready_tx, ready_rx) = watch::channel(None);

    let reaper = Reaper {
        stop: stop_rx,
        abort: abort_rx,
        exited: exited_tx,
        diagnostics: diagnostics.clone(),
        drain,
    };

    tokio::spawn(reap(child, group, reaper));

    let usage = Arc::new(Usage::default());
    let startup = Startup {
        stdout,
        password,
        limit,
        exited: exited_rx.clone(),
        diagnostics,
        usage: usage.clone(),
    };

    tokio::spawn(report_ready(startup, receipt, gate, ready_tx, abort_tx));

    Ok(ServerProcess {
        group: leader,
        ready: ready_rx,
        exited: exited_rx,
        usage,
        binary: None,
        _stop: stop_tx,
    })
}

struct Startup {
    stdout: Option<ChildStdout>,
    password: String,
    limit: Duration,
    exited: watch::Receiver<bool>,
    diagnostics: ServerDiagnostics,
    usage: Arc<Usage>,
}

struct Reaper {
    stop: oneshot::Receiver<()>,
    abort: oneshot::Receiver<()>,
    exited: watch::Sender<bool>,
    diagnostics: ServerDiagnostics,
    drain: Option<StderrDrain>,
}

async fn report_ready(
    startup: Startup,
    receipt: Option<Receipt>,
    gate: Option<Gate>,
    ready: watch::Sender<Option<Result<Live, String>>>,
    abort: oneshot::Sender<()>,
) {
    let diagnostics = startup.diagnostics.clone();
    let mut exited = startup.exited.clone();
    let result = match release(receipt, gate).await {
        Ok(()) => connect(startup).await,
        Err(error) => Err(error),
    };

    if result.is_err() {
        /* a dying server's status explains the failure */
        let _ = timeout(EXIT_SETTLE, exited.wait_for(|gone| *gone)).await;
        let _ = abort.send(());
    }

    ready.send_replace(Some(result.map_err(|error| diagnostics.explain(&error))));
}

/* record before release; crash leaves nothing running */
async fn release(receipt: Option<Receipt>, gate: Option<Gate>) -> Result<(), String> {
    recorded(receipt).await?;

    match gate {
        Some(gate) => gate.open().await,
        None => Err("opencode stdin unavailable".to_owned()),
    }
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
        diagnostics: startup.diagnostics,
        usage: startup.usage,
    };

    wait_ready(&live, deadline.saturating_duration_since(Instant::now())).await?;

    Ok(live)
}

async fn reap(mut child: Child, group: ProcessGroup, mut reaper: Reaper) {
    tokio::select! {
        status = child.wait() => {
            tracing::warn!(?status, "opencode server exited");
            reaper.diagnostics.exited(status.ok());
        }
        _ = &mut reaper.stop => tracing::debug!("stopping opencode server"),
        Ok(()) = &mut reaper.abort => tracing::debug!("opencode server failed to start"),
    }

    reaper.exited.send_replace(true);
    group.kill();

    match child.wait().await {
        Ok(_) => group.release(),
        Err(error) => tracing::warn!(%error, "could not reap opencode server"),
    }

    if let Some(mut drain) = reaper.drain {
        drain.settle(DRAIN_BOUND).await;
    }
}
