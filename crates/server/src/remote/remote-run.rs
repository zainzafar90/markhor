use std::net::TcpListener;
use std::process::Stdio;
use std::time::Duration;

use clap::Args;
use tokio::process::Command;
use tokio::time::timeout;

use crate::remote::argv::{probe_argv, tunnel_argv};
use crate::remote::error::{RemoteError, classify};
use crate::remote::host::validate_host;

const PROBE_TIMEOUT: Duration = Duration::from_secs(45);
const TUNNEL_SETTLE: Duration = Duration::from_millis(1500);
const DEFAULT_REMOTE_PORT: u16 = 7420;

#[derive(Debug, Args)]
pub struct RemoteArgs {
    #[arg(help = "ssh alias or [user@]hostname")]
    pub host: String,
    #[arg(long, default_value_t = DEFAULT_REMOTE_PORT, help = "Port the host's server listens on")]
    pub remote_port: u16,
}

fn free_local_port() -> Result<u16, String> {
    TcpListener::bind("127.0.0.1:0")
        .and_then(|listener| listener.local_addr())
        .map(|addr| addr.port())
        .map_err(|error| format!("no free local port: {error}"))
}

fn ssh(args: &[String]) -> Command {
    let mut command = Command::new("ssh");

    command.args(args).kill_on_drop(true);

    command
}

async fn probe(host: &str, remote_port: u16) -> Result<(), RemoteError> {
    let mut command = ssh(&probe_argv(host, remote_port));
    let run = command.stdin(Stdio::null()).output();
    let output = timeout(PROBE_TIMEOUT, run)
        .await
        .map_err(|_| RemoteError::TimedOut)?
        .map_err(|error| RemoteError::Other(format!("could not run ssh: {error}")))?;

    match output.status.success() {
        true => Ok(()),
        false => Err(classify(
            output.status.code(),
            &String::from_utf8_lossy(&output.stderr),
        )),
    }
}

async fn tunnel(host: &str, local_port: u16, remote_port: u16) -> Result<(), RemoteError> {
    let mut command = ssh(&tunnel_argv(host, local_port, remote_port));
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|error| RemoteError::Other(format!("could not run ssh: {error}")))?;
    let mut terminate = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate())
        .map_err(|error| RemoteError::Other(error.to_string()))?;

    /* ssh exits at once when the forward fails */
    if let Ok(status) = timeout(TUNNEL_SETTLE, child.wait()).await {
        let status = status.map_err(|error| RemoteError::Other(error.to_string()))?;
        let output = child.wait_with_output().await.ok();
        let stderr = output.map(|o| String::from_utf8_lossy(&o.stderr).into_owned());

        return Err(classify(status.code(), &stderr.unwrap_or_default()));
    }

    println!("Markhor on {host} is at http://127.0.0.1:{local_port}");
    println!("Pair a device with: ssh -- {host} markhor pair");

    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = terminate.recv() => {}
        _ = child.wait() => return Err(RemoteError::Other("the tunnel closed".to_owned())),
    }

    child
        .kill()
        .await
        .map_err(|error| RemoteError::Other(error.to_string()))
}

pub async fn run_remote(args: RemoteArgs) -> Result<(), String> {
    let host = validate_host(&args.host)?;
    let local_port = free_local_port()?;

    probe(host, args.remote_port)
        .await
        .map_err(|error| error.to_string())?;
    tunnel(host, local_port, args.remote_port)
        .await
        .map_err(|error| error.to_string())
}
