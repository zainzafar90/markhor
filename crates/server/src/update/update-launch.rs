use std::fs::OpenOptions;
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;
use std::process::{ExitStatus, Stdio};
use std::time::Duration;

use tokio::process::Command;
use tokio::sync::watch;

/* launchd kills the agent's process group on bootout */
#[cfg(target_os = "macos")]
fn installer_command(script: &Path, _log: &Path) -> Command {
    let mut command = Command::new("/bin/bash");

    command.arg(script).process_group(0);

    command
}

/* systemd kills the service's whole cgroup on restart */
#[cfg(not(target_os = "macos"))]
fn installer_command(script: &Path, log: &Path) -> Command {
    let unit = format!("markhor-update-{}", std::process::id());
    let mut command = Command::new("systemd-run");

    command
        .args(["--user", "--quiet", "--collect", "--wait", "--unit"])
        .arg(unit)
        .args(["--property", "StandardOutput=null", "--property"])
        .arg(format!("StandardError=append:{}", log.display()));

    for name in ["HOME", "USER", "PATH", "XDG_RUNTIME_DIR"] {
        if std::env::var_os(name).is_some() {
            command.arg(format!("--setenv={name}"));
        }
    }

    command.arg("/bin/bash").arg(script);

    command
}

/* stdout carries a pairing link; never keep it */
pub async fn run_installer(script: &Path, log: &Path) -> std::io::Result<ExitStatus> {
    let log_file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .mode(0o600)
        .open(log)?;
    let mut command = installer_command(script, log);

    command
        .current_dir(script.parent().unwrap_or(Path::new("/")))
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::from(log_file))
        .kill_on_drop(false);

    command.spawn()?.wait().await
}

/* the restart stops this server within the grace */
pub async fn restart_under_way(mut shutdown: watch::Receiver<bool>, grace: Duration) -> bool {
    tokio::select! {
        _ = shutdown.wait_for(|stop| *stop) => true,
        () = tokio::time::sleep(grace) => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn a_shutting_down_server_is_being_restarted() {
        let (stop, shutdown) = watch::channel(false);

        stop.send_replace(true);
        assert!(restart_under_way(shutdown, Duration::from_secs(30)).await);
    }

    #[tokio::test]
    async fn a_server_still_running_after_the_grace_was_not_restarted() {
        let (_stop, shutdown) = watch::channel(false);

        assert!(!restart_under_way(shutdown, Duration::from_millis(20)).await);
    }
}
